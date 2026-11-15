//! `lez-registry.toml`: the entry's fields in a file in the program repository (ADR-18), and `plan`,
//! which turns the file plus the live entry into the one transaction that is still missing.

use crate::author::{ListingChange, ListingSource};
use crate::config::{Id, parse_id};
use crate::error::SdkError;
use crate::write::RegisterArgs;
use registry_core::{BuildConfig, Entry, EntryFields, Kind, Patch};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Build {
    pub builder: String,
    pub manifest_path: String,
    pub bin: String,
    pub features: String,
}

/// One to one with the register arguments. The signing account is not in the file: it is a public
/// id given on the command line, and keys never leave the author's wallet.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Program account (base58).
    pub program: String,
    /// `deployer` (default) or `third-party`.
    #[serde(default)]
    pub kind: Option<String>,
    pub name: String,
    pub version: String,
    pub author_label: String,
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// IDL JSON file, relative to the manifest.
    pub idl: PathBuf,
    #[serde(default)]
    pub source_url: String,
    #[serde(default)]
    pub commit: String,
    /// CID of the source archive, with its SHA-256 (hex).
    #[serde(default)]
    pub source_archive: Option<String>,
    #[serde(default)]
    pub source_sha256: Option<String>,
    #[serde(default)]
    pub build: Build,
    /// The picture, text and links of the entry (ADR-29). Absent: the entry's listing is left alone.
    #[serde(default)]
    pub listing: Option<ListingSource>,
}

impl Manifest {
    pub fn parse(text: &str) -> Result<Self, SdkError> {
        let m: Self =
            toml::from_str(text).map_err(|e| SdkError::Config(format!("manifest: {e}")))?;
        m.program_id()?;
        m.kind()?;
        m.archive()?;
        Ok(m)
    }

    pub fn program_id(&self) -> Result<Id, SdkError> {
        parse_id(&self.program).ok_or_else(|| {
            SdkError::Config(format!(
                "manifest: program is not a 32-byte base58 id: {}",
                self.program
            ))
        })
    }

    pub fn kind(&self) -> Result<Kind, SdkError> {
        match self.kind.as_deref() {
            None | Some("deployer") => Ok(Kind::Deployer),
            Some("third-party") => Ok(Kind::ThirdParty),
            Some(k) => Err(SdkError::Config(format!(
                "manifest: kind must be \"deployer\" or \"third-party\", not {k:?}"
            ))),
        }
    }

    fn archive(&self) -> Result<Option<(String, [u8; 32])>, SdkError> {
        match (&self.source_archive, &self.source_sha256) {
            (None, None) => Ok(None),
            (Some(c), Some(h)) => {
                let sha = hex::decode(h).ok().and_then(|v| v.try_into().ok());
                Ok(Some((
                    c.clone(),
                    sha.ok_or_else(|| {
                        SdkError::Config("manifest: source_sha256 is not 64 hex digits".into())
                    })?,
                )))
            }
            _ => Err(SdkError::Config(
                "manifest: source_archive and source_sha256 go together".into(),
            )),
        }
    }

    fn build_config(&self, locked: bool) -> BuildConfig {
        let b = self.build.clone();
        BuildConfig {
            builder: b.builder,
            manifest_path: b.manifest_path,
            bin: b.bin,
            features: b.features,
            locked,
        }
    }
}

/// What is still missing on chain.
#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Register(RegisterArgs),
    /// Only the fields that differ.
    Update(Patch),
    UpToDate,
}

/// `current` is the entry this author would write: the deployer entry of the program, or this
/// author's own third-party entry. `idl_cid` is only used when there is no entry or the IDL changed.
/// `idl_sha256` is the canonical hash of the local IDL, `image_id` the one the loader holds now.
/// `listing` is the wanted pointer: `Set` is compared by hash, so the same manifest is no change.
pub fn plan(
    m: &Manifest,
    author: Id,
    current: Option<&Entry>,
    idl_cid: &str,
    idl_sha256: [u8; 32],
    image_id: [u8; 32],
    listing: &ListingChange,
) -> Result<Action, SdkError> {
    let (kind, program) = (m.kind()?, m.program_id()?);
    let archive = m.archive()?;
    let Some(e) = current else {
        let (source_cid, source_sha256) = archive.unzip();
        let (listing_cid, listing_sha256) = listing.for_register();
        let fields = EntryFields {
            name: m.name.clone(),
            version: m.version.clone(),
            author_label: m.author_label.clone(),
            description: m.description.clone(),
            tags: m.tags.clone(),
            idl_cid: idl_cid.into(),
            idl_sha256,
            listing_cid,
            listing_sha256,
            image_id,
            source_url: m.source_url.clone(),
            source_commit: m.commit.clone(),
            source_cid,
            source_sha256,
            build: m.build_config(true),
        };
        return Ok(Action::Register(RegisterArgs {
            kind,
            program,
            fields,
        }));
    };
    if e.author.0 != author {
        return Err(SdkError::Config(format!(
            "{} already has a deployer entry by {}. To list it too, set kind = \"third-party\" in the manifest.",
            m.program,
            bs58::encode(e.author.0).into_string()
        )));
    }
    if e.name != m.name {
        return Err(SdkError::Config(format!(
            "the name of an entry is frozen: it is {:?}, the manifest says {:?}",
            e.name, m.name
        )));
    }
    let mut p = Patch::default();
    let diff = |cur: &String, new: &String| (cur != new).then(|| new.clone());
    p.version = diff(&e.version, &m.version);
    p.description = diff(&e.description, &m.description);
    p.author_label = diff(&e.author_label, &m.author_label);
    p.source_url = diff(&e.source_url, &m.source_url);
    p.source_commit = diff(&e.source_commit, &m.commit);
    p.tags = (e.tags != m.tags).then(|| m.tags.clone());
    if e.idl_sha256 != idl_sha256 {
        (p.idl_cid, p.idl_sha256) = (Some(idl_cid.into()), Some(idl_sha256));
    }
    if e.image_id != image_id {
        p.image_id = Some(image_id);
    }
    // Compared by hash: the same manifest is no change, whatever CID the node gave it.
    match listing {
        ListingChange::Set(_, h) if e.listing_cid.is_empty() || e.listing_sha256 != *h => {
            listing.on_patch(&mut p)
        }
        ListingChange::Clear if !e.listing_cid.is_empty() => listing.on_patch(&mut p),
        _ => {}
    }
    // A patch can set the archive, not clear it: a manifest without one leaves the entry's alone.
    if let Some((cid, sha)) =
        archive.filter(|(c, s)| e.source_cid.as_ref() != Some(c) || e.source_sha256 != Some(*s))
    {
        (p.source_cid, p.source_sha256) = (Some(cid), Some(sha));
    }
    let b = m.build_config(e.build.locked);
    if b != e.build {
        p.build = Some(b);
    }
    Ok(if p == Patch::default() {
        Action::UpToDate
    } else {
        Action::Update(p)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use registry_core::AccountId;

    const A: Id = [1; 32];
    const IMG: [u8; 32] = [7; 32];
    const SHA: [u8; 32] = [3; 32];
    const L: ListingChange = ListingChange::Leave;

    fn m() -> Manifest {
        Manifest::parse(&format!(
            "program = \"{}\"\nname = \"hello\"\nversion = \"0.1.0\"\nauthor_label = \"me\"\ndescription = \"d\"\ntags = [\"a\"]\nidl = \"idl.json\"\n\
             [build]\nbin = \"hello\"\n",
            bs58::encode([5u8; 32]).into_string()
        ))
        .unwrap()
    }

    fn entry(m: &Manifest) -> Entry {
        Entry {
            layout: 1,
            kind: Kind::Deployer,
            program: AccountId([5; 32]),
            image_id: IMG,
            author: AccountId(A),
            name: m.name.clone(),
            version: m.version.clone(),
            author_label: m.author_label.clone(),
            description: m.description.clone(),
            tags: m.tags.clone(),
            idl_cid: "cid".into(),
            idl_sha256: SHA,
            listing_cid: String::new(),
            listing_sha256: [0; 32],
            source_url: String::new(),
            source_commit: String::new(),
            source_cid: None,
            source_sha256: None,
            build: m.build_config(true),
            registered_at_ms: 0,
            updated_at_ms: 0,
            revision: 0,
            seq: 0,
            prev_global: None,
            prev_by_author: None,
            prev_third_party: None,
        }
    }

    #[test]
    fn no_entry_registers() {
        let a = plan(&m(), A, None, "cid", SHA, IMG, &L).unwrap();
        let Action::Register(r) = a else {
            panic!("{a:?}")
        };
        assert_eq!(
            (r.kind, r.fields.name.as_str(), r.fields.idl_cid.as_str()),
            (Kind::Deployer, "hello", "cid")
        );
    }

    #[test]
    fn own_entry_with_changes_updates_only_those() {
        let mut e = entry(&m());
        e.version = "0.0.9".into();
        let Action::Update(p) = plan(&m(), A, Some(&e), "new", SHA, IMG, &L).unwrap() else {
            panic!()
        };
        assert_eq!(
            p,
            Patch {
                version: Some("0.1.0".into()),
                ..Patch::default()
            }
        );
        // An IDL change pushes the new pointer, and the stale image id follows the loader.
        e.image_id = [8; 32];
        let Action::Update(p) = plan(&m(), A, Some(&e), "new", [4; 32], IMG, &L).unwrap() else {
            panic!()
        };
        assert_eq!(
            (p.idl_cid, p.idl_sha256, p.image_id),
            (Some("new".into()), Some([4; 32]), Some(IMG))
        );
    }

    #[test]
    fn equal_is_up_to_date() {
        assert_eq!(
            plan(&m(), A, Some(&entry(&m())), "ignored", SHA, IMG, &L).unwrap(),
            Action::UpToDate
        );
    }

    #[test]
    fn name_change_and_other_author_are_errors() {
        let mut e = entry(&m());
        e.name = "other".into();
        assert!(
            plan(&m(), A, Some(&e), "c", SHA, IMG, &L)
                .unwrap_err()
                .to_string()
                .contains("frozen")
        );
        let e = entry(&m());
        let err = plan(&m(), [2; 32], Some(&e), "c", SHA, IMG, &L)
            .unwrap_err()
            .to_string();
        assert!(err.contains("kind = \"third-party\""), "{err}");
    }

    #[test]
    fn parse_rejects_bad_fields() {
        assert!(Manifest::parse("program = \"x\"").is_err());
        let ok = format!("{}\nbogus = 1", m_text());
        assert!(Manifest::parse(&ok).is_err());
        assert!(Manifest::parse(&format!("{}\nsource_archive = \"c\"", m_text())).is_err());
        assert!(Manifest::parse(&format!("{}\nkind = \"x\"", m_text())).is_err());
    }

    fn m_text() -> String {
        format!(
            "program = \"{}\"\nname = \"n\"\nversion = \"1\"\nauthor_label = \"a\"\ndescription = \"d\"\nidl = \"i.json\"",
            bs58::encode([5u8; 32]).into_string()
        )
    }

    fn plan_patch(e: &Entry, l: &ListingChange) -> Option<Patch> {
        match plan(&m(), A, Some(e), "c", SHA, IMG, l).unwrap() {
            Action::Update(p) => Some(p),
            _ => None,
        }
    }

    #[test]
    fn listing_register_carries_the_pair_and_leave_sends_none() {
        let set = ListingChange::Set("lcid".into(), [9; 32]);
        let Action::Register(r) = plan(&m(), A, None, "c", SHA, IMG, &set).unwrap() else {
            panic!()
        };
        assert_eq!(
            (r.fields.listing_cid.as_str(), r.fields.listing_sha256),
            ("lcid", [9; 32])
        );
        for l in [L, ListingChange::Clear] {
            let Action::Register(r) = plan(&m(), A, None, "c", SHA, IMG, &l).unwrap() else {
                panic!()
            };
            assert_eq!(
                (r.fields.listing_cid.as_str(), r.fields.listing_sha256),
                ("", [0; 32])
            );
        }
    }

    #[test]
    fn listing_set_change_clear_and_untouched() {
        let mut e = entry(&m());
        // Set on an entry with none: the pair goes in the patch and nothing else.
        let set = ListingChange::Set("a".into(), [9; 32]);
        let p = plan_patch(&e, &set).unwrap();
        assert_eq!(
            (p.listing_cid.as_deref(), p.listing_sha256),
            (Some("a"), Some([9; 32]))
        );
        assert_eq!(
            Patch {
                listing_cid: p.listing_cid,
                listing_sha256: p.listing_sha256,
                ..Patch::default()
            },
            plan_patch(&e, &set).unwrap()
        );
        // The same hash is no change, even under another CID. Leave is no change.
        (e.listing_cid, e.listing_sha256) = ("a".into(), [9; 32]);
        assert!(plan_patch(&e, &ListingChange::Set("other".into(), [9; 32])).is_none());
        assert!(plan_patch(&e, &L).is_none());
        // A different hash is a change.
        let p = plan_patch(&e, &ListingChange::Set("b".into(), [8; 32])).unwrap();
        assert_eq!(p.listing_sha256, Some([8; 32]));
        // Clear empties the pair, and clearing nothing is no change.
        let p = plan_patch(&e, &ListingChange::Clear).unwrap();
        assert_eq!(
            (p.listing_cid.as_deref(), p.listing_sha256),
            (Some(""), Some([0; 32]))
        );
        (e.listing_cid, e.listing_sha256) = (String::new(), [0; 32]);
        assert!(plan_patch(&e, &ListingChange::Clear).is_none());
    }

    #[test]
    fn listing_table_parses_and_unknown_keys_are_refused() {
        let t = format!(
            "{}\n[listing]\nicon = \"i.png\"\n[[listing.link]]\nlabel = \"Docs\"\nurl = \"https://x.org\"",
            m_text()
        );
        let m = Manifest::parse(&t).unwrap();
        let l = m.listing.unwrap();
        assert_eq!((l.icon.unwrap().to_str(), l.link.len()), (Some("i.png"), 1));
        assert!(Manifest::parse(&format!("{}\n[listing]\nbogus = 1", m_text())).is_err());
        assert!(Manifest::parse(&m_text()).unwrap().listing.is_none());
    }
}
