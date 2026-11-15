//! Local verify results and the user's trusted publishers (ADR-08, ADR-19, ADR-26).
//!
//! `verified.json` sits next to `config.toml`: `{ registry_id_hex: { key: Mark } }`. The key is
//! `hex(program)` for a deployer entry and `hex(program):hex(author)` for a third-party entry.
//! A record keeps the last result of `verify` and the claim hash it was about. It counts only
//! while the live entry hashes to the same claim and the live loader header still shows the
//! entry's image id, so an update that swaps source or build, or a repointed header, silently
//! retires it. A failed build or an unavailable source also lapses on any update (`revision`).

use crate::config::{Config, Id, config_path};
use crate::error::SdkError;
use crate::resolve::{Freshness, Resolved};
use registry_core::{Entry, Kind};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::{fs, io};

/// The six states a UI tells apart. Only `Match`, `Mismatch`, `BuildFailed` and `SourceUnavailable`
/// are ever written; `Stale` is a live chain fact and `Unverified` is the absence of a record.
/// Unknown text (a newer writer, a hand edit) reads as `Unverified`, never as `Match`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TrustState {
    Match,
    Mismatch,
    Stale,
    BuildFailed,
    SourceUnavailable,
    #[serde(other)]
    Unverified,
}

impl TrustState {
    pub fn name(self) -> &'static str {
        match self {
            Self::Match => "match",
            Self::Mismatch => "mismatch",
            Self::Stale => "stale",
            Self::BuildFailed => "build-failed",
            Self::SourceUnavailable => "source-unavailable",
            Self::Unverified => "unverified",
        }
    }
}

/// Why a run ended as it did. A closed list of codes with fixed sentences: nothing from an error
/// message, a path or a URL is ever stored. Unknown text reads as `Other`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    ImageIdDiffers,
    ElfDiffers,
    NoStorageNode,
    ArchiveNotFound,
    ArchiveHashDiffers,
    ArchiveInvalid,
    GitOff,
    NoSource,
    GitFailed,
    CommitDiffers,
    LocalError,
    #[serde(other)]
    Other,
}

impl Reason {
    pub const ALL: [Reason; 12] = [
        Self::ImageIdDiffers,
        Self::ElfDiffers,
        Self::NoStorageNode,
        Self::ArchiveNotFound,
        Self::ArchiveHashDiffers,
        Self::ArchiveInvalid,
        Self::GitOff,
        Self::NoSource,
        Self::GitFailed,
        Self::CommitDiffers,
        Self::LocalError,
        Self::Other,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::ImageIdDiffers => "image-id-differs",
            Self::ElfDiffers => "elf-differs",
            Self::NoStorageNode => "no-storage-node",
            Self::ArchiveNotFound => "archive-not-found",
            Self::ArchiveHashDiffers => "archive-hash-differs",
            Self::ArchiveInvalid => "archive-invalid",
            Self::GitOff => "git-off",
            Self::NoSource => "no-source",
            Self::GitFailed => "git-failed",
            Self::CommitDiffers => "commit-differs",
            Self::LocalError => "local-error",
            Self::Other => "other",
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Self::ImageIdDiffers => "The rebuilt image ID differs from the one on chain.",
            Self::ElfDiffers => {
                "The image ID matches, but the deployed program bytes differ from the rebuild."
            }
            Self::NoStorageNode => {
                "No storage node is set up, so the source archive was not fetched."
            }
            Self::ArchiveNotFound => "The storage node did not return the source archive.",
            Self::ArchiveHashDiffers => {
                "The fetched archive does not have the SHA-256 that the entry names."
            }
            Self::ArchiveInvalid => "The source archive did not unpack.",
            Self::GitOff => "The entry has no source archive and fetching from git is turned off.",
            Self::NoSource => "The entry names no source archive and no usable repository.",
            Self::GitFailed => "git did not fetch the registered commit.",
            Self::CommitDiffers => {
                "The repository gave a different commit from the one in the entry."
            }
            Self::LocalError => "A local file error stopped the run.",
            Self::Other => "No further detail was recorded.",
        }
    }
}

/// What a run concluded, as `set_result` takes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    pub verdict: TrustState,
    pub reason: Option<Reason>,
    pub rebuilt_image_id: Option<[u8; 32]>,
    /// The run also compared the deployed ELF bytes.
    pub elf: bool,
}

impl Outcome {
    /// A plain match: a finished rebuild with the same image id, no ELF comparison.
    pub fn matched(rebuilt_image_id: Option<[u8; 32]>) -> Self {
        Self {
            verdict: TrustState::Match,
            reason: None,
            rebuilt_image_id,
            elf: false,
        }
    }
}

fn is_match(v: &TrustState) -> bool {
    *v == TrustState::Match
}

fn match_verdict() -> TrustState {
    TrustState::Match
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    pub image_id: String,
    pub commit: String,
    pub builder: String,
    pub at_ms: u64,
    /// Hex of [`claim`] for a match; empty for every other verdict, so a client that knows only
    /// this field reads "no mark" and never a match.
    pub claim: String,
    /// Absent in old files, which only ever held a match.
    #[serde(default = "match_verdict")]
    pub verdict: TrustState,
    /// Hex of the claim the run was about. Empty (old files) means `claim`.
    #[serde(default)]
    pub subject: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<Reason>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rebuilt_image_id: Option<String>,
    #[serde(default)]
    pub elf: bool,
    /// The entry's `revision` at run time.
    #[serde(default)]
    pub revision: u32,
}

impl Mark {
    fn subject(&self) -> &str {
        if self.subject.is_empty() {
            &self.claim
        } else {
            &self.subject
        }
    }
}

type Store = BTreeMap<String, BTreeMap<String, Mark>>;

/// sha256(image_id || source_commit || source_sha256 or 32 zero bytes || borsh(build)).
pub fn claim(e: &Entry) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(e.image_id);
    h.update(e.source_commit.as_bytes());
    h.update(e.source_sha256.unwrap_or([0; 32]));
    h.update(borsh::to_vec(&e.build).expect("borsh to a Vec cannot fail"));
    h.finalize().into()
}

/// The record slot of an entry: `hex(program)`, plus `:hex(author)` for a third-party entry.
pub fn key(e: &Entry) -> String {
    match e.kind {
        Kind::Deployer => hex::encode(e.program.0),
        Kind::ThirdParty => format!("{}:{}", hex::encode(e.program.0), hex::encode(e.author.0)),
    }
}

pub fn marks_path() -> Option<PathBuf> {
    Some(config_path()?.with_file_name("verified.json"))
}

pub fn is_trusted(cfg: &Config, author: &Id) -> bool {
    cfg.is_trusted(author)
}

fn load(path: &Path) -> Result<Store, SdkError> {
    match fs::read_to_string(path) {
        Ok(s) => serde_json::from_str(&s)
            .map_err(|e| SdkError::Config(format!("{}: {e}", path.display()))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Store::new()),
        Err(e) => Err(SdkError::Config(e.to_string())),
    }
}

/// Whether a run that concludes `new` must leave `old` (same claim) on file.
fn keeps(old: &Mark, new: &Outcome) -> bool {
    let inconclusive = matches!(
        new.verdict,
        TrustState::BuildFailed | TrustState::SourceUnavailable
    );
    (inconclusive && matches!(old.verdict, TrustState::Match | TrustState::Mismatch))
        || (old.verdict == TrustState::Mismatch
            && old.reason == Some(Reason::ElfDiffers)
            && new.verdict == TrustState::Match
            && !new.elf)
}

/// Record the result of a run, replacing any earlier record of the entry. `None` means the record
/// on file was kept: an inconclusive run does not replace a match or a mismatch of the same
/// claim, and a plain match does not replace `elf-differs`. Only the four written verdicts are
/// recorded.
pub fn set_result_at(
    cfg: &Config,
    entry: &Entry,
    outcome: &Outcome,
    at_ms: u64,
    path: &Path,
) -> Result<Option<Mark>, SdkError> {
    if matches!(outcome.verdict, TrustState::Stale | TrustState::Unverified) {
        return Err(SdkError::Config(format!(
            "a {} result is not recorded",
            outcome.verdict.name()
        )));
    }
    let io = |e: io::Error| SdkError::Config(e.to_string());
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(io)?;
    }
    // The advisory lock (flock, released on drop) spans read, modify and rename, so concurrent
    // writers, threads or processes, cannot lose each other's update.
    // ponytail: advisory only, a writer that ignores the lock file (an older build) can still
    // race; the unique temp file and rename keep the file itself whole either way.
    let lock = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path.with_extension("json.lock"))
        .map_err(io)?;
    lock.lock().map_err(io)?;
    let mut store = load(path)?;
    let subject = hex::encode(claim(entry));
    let slot = store.entry(hex::encode(cfg.registry_id)).or_default();
    let key = key(entry);
    if let Some(old) = slot.get(&key)
        && old.subject() == subject
        && keeps(old, outcome)
    {
        return Ok(None);
    }
    let cut = |s: &str| s.chars().take(128).collect::<String>();
    let mark = Mark {
        image_id: hex::encode(entry.image_id),
        commit: cut(&entry.source_commit),
        builder: cut(&entry.build.builder),
        at_ms,
        claim: if outcome.verdict == TrustState::Match {
            subject.clone()
        } else {
            String::new()
        },
        verdict: outcome.verdict,
        subject,
        reason: outcome.reason,
        rebuilt_image_id: outcome.rebuilt_image_id.map(hex::encode),
        elf: outcome.elf,
        revision: entry.revision,
    };
    slot.insert(key, mark.clone());
    // a temp file no other writer shares, in the same directory so the rename stays atomic
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let tmp = path.with_extension(format!(
        "json.{}.{}.tmp",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let bytes = serde_json::to_vec_pretty(&store).expect("plain map");
    let done = fs::write(&tmp, bytes).and_then(|_| fs::rename(&tmp, path));
    if let Err(e) = done {
        let _ = fs::remove_file(&tmp);
        return Err(io(e));
    }
    Ok(Some(mark))
}

/// The records of one registry, read from the mark file once. A list of rows loads it one time
/// and asks per row, instead of one file read per row.
#[derive(Debug, Default)]
pub struct Results(BTreeMap<String, Mark>);

impl Results {
    pub fn load(cfg: &Config) -> Result<Self, SdkError> {
        Self::load_at(cfg, &default_path()?)
    }

    pub fn load_at(cfg: &Config, path: &Path) -> Result<Self, SdkError> {
        let mut store = load(path)?;
        Ok(Self(
            store
                .remove(&hex::encode(cfg.registry_id))
                .unwrap_or_default(),
        ))
    }

    /// A record sits under the key of `entry`. It may count or not.
    pub fn recorded(&self, entry: &Entry) -> bool {
        self.0.contains_key(&key(entry))
    }

    /// The record for `entry`, whatever its verdict, only while it counts (rule 1.6).
    pub fn counted(&self, entry: &Entry, live_image_id: [u8; 32]) -> Option<&Mark> {
        if entry.image_id != live_image_id {
            return None;
        }
        self.0.get(&key(entry)).filter(|m| {
            let lapses = matches!(
                m.verdict,
                TrustState::BuildFailed | TrustState::SourceUnavailable
            );
            let written = !matches!(m.verdict, TrustState::Stale | TrustState::Unverified);
            written
                && m.subject() == hex::encode(claim(entry))
                && (!lapses || m.revision == entry.revision)
        })
    }
}

/// The record for `entry` under the config's registry, whatever its verdict, only while it counts.
pub fn local_result_at(
    cfg: &Config,
    entry: &Entry,
    live_image_id: [u8; 32],
    path: &Path,
) -> Result<Option<Mark>, SdkError> {
    Ok(Results::load_at(cfg, path)?
        .counted(entry, live_image_id)
        .cloned())
}

fn default_path() -> Result<PathBuf, SdkError> {
    marks_path()
        .ok_or_else(|| SdkError::Config("no $HOME or $XDG_CONFIG_HOME for verified.json".into()))
}

pub fn set_result(
    cfg: &Config,
    entry: &Entry,
    outcome: &Outcome,
    at_ms: u64,
) -> Result<Option<Mark>, SdkError> {
    set_result_at(cfg, entry, outcome, at_ms, &default_path()?)
}

pub fn local_result(
    cfg: &Config,
    entry: &Entry,
    live_image_id: [u8; 32],
) -> Result<Option<Mark>, SdkError> {
    local_result_at(cfg, entry, live_image_id, &default_path()?)
}

/// Record that `entry` was rebuilt locally and matched. A match-only wrapper of [`set_result_at`].
/// Errs when the record on file is a stricter result for the same claim (`elf-differs`).
pub fn set_mark_at(cfg: &Config, entry: &Entry, at_ms: u64, path: &Path) -> Result<Mark, SdkError> {
    set_result_at(cfg, entry, &Outcome::matched(None), at_ms, path)?.ok_or_else(|| {
        SdkError::Config("a stricter result for this claim is on file; run verify --elf".into())
    })
}

/// The match for `entry` under the config's registry, only while it still holds.
pub fn local_mark_at(
    cfg: &Config,
    entry: &Entry,
    live_image_id: [u8; 32],
    path: &Path,
) -> Result<Option<Mark>, SdkError> {
    Ok(local_result_at(cfg, entry, live_image_id, path)?.filter(|m| is_match(&m.verdict)))
}

pub fn set_mark(cfg: &Config, entry: &Entry, at_ms: u64) -> Result<Mark, SdkError> {
    set_mark_at(cfg, entry, at_ms, &default_path()?)
}

pub fn local_mark(
    cfg: &Config,
    entry: &Entry,
    live_image_id: [u8; 32],
) -> Result<Option<Mark>, SdkError> {
    local_mark_at(cfg, entry, live_image_id, &default_path()?)
}

/// The record for the entry of `r`, whatever its verdict, looked up only for a fresh entry (a
/// record is about the image the loader holds). The lookup `show` and the FFI repeat.
pub fn result_for(cfg: &Config, r: &Resolved) -> Result<Option<Mark>, SdkError> {
    match &r.entry {
        Some(e) if r.freshness == Some(Freshness::Fresh) => local_result(cfg, e, e.image_id),
        _ => Ok(None),
    }
}

/// The one state function (1.8): `stale` wins, then the verdict of a record that counts, else
/// `unverified`. `result` is what [`local_result`] returned.
pub fn trust_state(freshness: Option<Freshness>, result: Option<&Mark>) -> TrustState {
    match (freshness, result) {
        (Some(Freshness::Stale), _) => TrustState::Stale,
        (Some(Freshness::Fresh), Some(m))
            if !matches!(m.verdict, TrustState::Stale | TrustState::Unverified) =>
        {
            m.verdict
        }
        _ => TrustState::Unverified,
    }
}

/// The one JSON rendering of a record. All nine keys are always present; `null` where none applies.
pub fn result_json(m: &Mark) -> serde_json::Value {
    serde_json::json!({
        "verdict": m.verdict.name(),
        "at_ms": m.at_ms,
        "image_id": m.image_id,
        "commit": m.commit,
        "builder": m.builder,
        "rebuilt_image_id": m.rebuilt_image_id,
        "elf": m.elf,
        "reason": m.reason.map(Reason::name),
        "reason_text": m.reason.map(Reason::text),
    })
}

#[cfg(test)]
mod marks_tests {
    use super::*;
    use registry_core::{AccountId, BuildConfig, Kind};

    const IMG: [u8; 32] = [3; 32];

    fn cfg(reg: u8) -> Config {
        Config {
            registry_id: [reg; 32],
            ..Config::default()
        }
    }

    fn entry() -> Entry {
        Entry {
            layout: 1,
            kind: Kind::Deployer,
            program: AccountId([5; 32]),
            image_id: IMG,
            author: AccountId([6; 32]),
            name: "counter".into(),
            version: "1.0.0".into(),
            author_label: "a".into(),
            description: "d".into(),
            tags: vec![],
            idl_cid: String::new(),
            idl_sha256: [0; 32],
            listing_cid: String::new(),
            listing_sha256: [0; 32],
            source_url: String::new(),
            source_commit: "abc".into(),
            source_cid: None,
            source_sha256: None,
            build: BuildConfig {
                builder: "b@sha256:1".into(),
                manifest_path: "m".into(),
                bin: "x".into(),
                features: String::new(),
                locked: true,
            },
            registered_at_ms: 1,
            updated_at_ms: 1,
            revision: 0,
            seq: 0,
            prev_global: None,
            prev_by_author: None,
            prev_third_party: None,
        }
    }

    fn dir() -> (tempfile::TempDir, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("cfg/verified.json");
        (d, p)
    }

    #[test]
    fn mark_returned_when_everything_matches() {
        let (_d, p) = dir();
        let e = entry();
        assert_eq!(local_mark_at(&cfg(1), &e, IMG, &p).unwrap(), None);
        let m = set_mark_at(&cfg(1), &e, 42, &p).unwrap();
        assert_eq!(
            local_mark_at(&cfg(1), &e, IMG, &p).unwrap(),
            Some(m.clone())
        );
        assert_eq!(
            (m.at_ms, m.commit.as_str(), m.builder.as_str()),
            (42, "abc", "b@sha256:1")
        );
    }

    #[test]
    fn ignored_after_header_repoint() {
        let (_d, p) = dir();
        let e = entry();
        set_mark_at(&cfg(1), &e, 1, &p).unwrap();
        assert_eq!(local_mark_at(&cfg(1), &e, [4; 32], &p).unwrap(), None);
        // an update pointing the entry at a new image, header following it, is a new claim
        let moved = Entry {
            image_id: [4; 32],
            ..e
        };
        assert_eq!(local_mark_at(&cfg(1), &moved, [4; 32], &p).unwrap(), None);
    }

    #[test]
    fn ignored_under_another_registry() {
        let (_d, p) = dir();
        let e = entry();
        set_mark_at(&cfg(1), &e, 1, &p).unwrap();
        assert_eq!(local_mark_at(&cfg(2), &e, IMG, &p).unwrap(), None);
        assert!(local_mark_at(&cfg(1), &e, IMG, &p).unwrap().is_some());
    }

    #[test]
    fn ignored_after_update_of_source_or_build() {
        let (_d, p) = dir();
        let e = entry();
        set_mark_at(&cfg(1), &e, 1, &p).unwrap();
        let commit = Entry {
            source_commit: "def".into(),
            ..e.clone()
        };
        let sha = Entry {
            source_sha256: Some([1; 32]),
            ..e.clone()
        };
        let mut build = e.clone();
        build.build.locked = false;
        for changed in [commit, sha, build] {
            assert_eq!(local_mark_at(&cfg(1), &changed, IMG, &p).unwrap(), None);
        }
    }

    #[test]
    fn second_program_and_remark_keep_one_mark_each() {
        let (_d, p) = dir();
        let e = entry();
        let other = Entry {
            program: AccountId([8; 32]),
            ..e.clone()
        };
        set_mark_at(&cfg(1), &e, 1, &p).unwrap();
        set_mark_at(&cfg(1), &other, 2, &p).unwrap();
        set_mark_at(&cfg(1), &e, 3, &p).unwrap();
        assert_eq!(
            local_mark_at(&cfg(1), &e, IMG, &p).unwrap().unwrap().at_ms,
            3
        );
        assert_eq!(
            local_mark_at(&cfg(1), &other, IMG, &p)
                .unwrap()
                .unwrap()
                .at_ms,
            2
        );
    }

    #[test]
    fn malformed_file_is_an_error_and_trust_is_empty_by_default() {
        let (_d, p) = dir();
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, "not json").unwrap();
        assert!(matches!(
            local_mark_at(&cfg(1), &entry(), IMG, &p),
            Err(SdkError::Config(_))
        ));
        let c = cfg(1);
        assert!(!is_trusted(&c, &[6; 32]));
        let t = Config {
            trusted_publishers: vec![[6; 32]],
            ..c
        };
        assert!(is_trusted(&t, &[6; 32]));
    }

    fn out(verdict: TrustState, reason: Option<Reason>, elf: bool) -> Outcome {
        Outcome {
            verdict,
            reason,
            rebuilt_image_id: Some([9; 32]),
            elf,
        }
    }

    fn put(e: &Entry, o: &Outcome, at: u64, p: &Path) -> Option<Mark> {
        set_result_at(&cfg(1), e, o, at, p).unwrap()
    }

    fn get(e: &Entry, p: &Path) -> Option<Mark> {
        local_result_at(&cfg(1), e, IMG, p).unwrap()
    }

    const FOUR: [TrustState; 4] = [
        TrustState::Match,
        TrustState::Mismatch,
        TrustState::BuildFailed,
        TrustState::SourceUnavailable,
    ];

    #[test]
    fn old_format_file_loads_and_counts() {
        let (_d, p) = dir();
        let e = entry();
        let old = format!(
            r#"{{"{}":{{"{}":{{"image_id":"{}","commit":"abc","builder":"b@sha256:1","at_ms":7,"claim":"{}"}}}}}}"#,
            hex::encode([1u8; 32]),
            hex::encode(e.program.0),
            hex::encode(IMG),
            hex::encode(claim(&e)),
        );
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, old).unwrap();
        let m = local_mark_at(&cfg(1), &e, IMG, &p).unwrap().unwrap();
        assert_eq!(
            (m.verdict, m.at_ms, m.elf, m.revision, m.reason),
            (TrustState::Match, 7, false, 0, None)
        );
        assert_eq!(get(&e, &p), Some(m));
    }

    #[test]
    fn old_reader_never_sees_a_failure_as_a_match() {
        #[derive(Deserialize)]
        struct Old {
            claim: String,
        }
        let (_d, p) = dir();
        let e = entry();
        put(
            &e,
            &out(TrustState::Mismatch, Some(Reason::ImageIdDiffers), false),
            1,
            &p,
        );
        let raw: BTreeMap<String, BTreeMap<String, Old>> =
            serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
        let old = &raw[&hex::encode([1u8; 32])][&hex::encode(e.program.0)];
        assert_ne!(old.claim, hex::encode(claim(&e)));
        assert_eq!(old.claim, "");
        // the hash is kept in `subject`, and a match keeps both fields equal
        let m = get(&e, &p).unwrap();
        assert_eq!(m.subject, hex::encode(claim(&e)));
        put(&e, &out(TrustState::Match, None, false), 2, &p);
        let m = get(&e, &p).unwrap();
        assert_eq!(
            (m.claim.clone(), m.verdict),
            (m.subject.clone(), TrustState::Match)
        );
    }

    #[test]
    fn deployer_and_third_party_records_live_together() {
        let (_d, p) = dir();
        let dep = entry();
        let tp = Entry {
            kind: Kind::ThirdParty,
            ..dep.clone()
        };
        assert_eq!(key(&dep), hex::encode([5; 32]));
        assert_eq!(
            key(&tp),
            format!("{}:{}", hex::encode([5; 32]), hex::encode([6; 32]))
        );
        put(&dep, &out(TrustState::Match, None, false), 1, &p);
        put(
            &tp,
            &out(TrustState::Mismatch, Some(Reason::ElfDiffers), true),
            2,
            &p,
        );
        assert_eq!(get(&dep, &p).unwrap().verdict, TrustState::Match);
        assert_eq!(get(&tp, &p).unwrap().verdict, TrustState::Mismatch);
        assert!(local_mark_at(&cfg(1), &tp, IMG, &p).unwrap().is_none());
    }

    #[test]
    fn revision_bump_retires_only_the_inconclusive_verdicts() {
        let (_d, p) = dir();
        let e = entry();
        let bumped = Entry {
            revision: 1,
            ..e.clone()
        };
        for v in FOUR {
            let _ = fs::remove_file(&p);
            put(&e, &out(v, None, false), 1, &p);
            assert!(get(&e, &p).is_some());
            let counts = matches!(v, TrustState::Match | TrustState::Mismatch);
            assert_eq!(get(&bumped, &p).is_some(), counts, "{v:?}");
        }
    }

    #[test]
    fn listing_is_not_part_of_the_claim() {
        let (_d, p) = dir();
        let e = entry();
        let listed = Entry {
            listing_cid: "zList".into(),
            listing_sha256: [7; 32],
            revision: e.revision + 1,
            ..e.clone()
        };
        assert_eq!(claim(&listed), claim(&e));
        put(&e, &out(TrustState::Match, None, false), 1, &p);
        assert_eq!(get(&listed, &p).unwrap().verdict, TrustState::Match);
    }

    #[test]
    fn claim_change_retires_all_four_verdicts() {
        let (_d, p) = dir();
        let e = entry();
        let moved = Entry {
            source_commit: "def".into(),
            ..e.clone()
        };
        for v in FOUR {
            let _ = fs::remove_file(&p);
            put(&e, &out(v, None, false), 1, &p);
            assert!(get(&e, &p).is_some());
            assert_eq!(get(&moved, &p), None, "{v:?}");
        }
    }

    #[test]
    fn inconclusive_run_keeps_a_same_claim_result_only() {
        let (_d, p) = dir();
        let e = entry();
        for kept in [
            out(TrustState::Match, None, false),
            out(TrustState::Mismatch, Some(Reason::ImageIdDiffers), false),
        ] {
            put(&e, &kept, 1, &p);
            for weak in [TrustState::BuildFailed, TrustState::SourceUnavailable] {
                assert_eq!(put(&e, &out(weak, None, false), 2, &p), None);
                let m = get(&e, &p).unwrap();
                assert_eq!((m.verdict, m.at_ms), (kept.verdict, 1));
            }
        }
        // another claim on file: the inconclusive run replaces it
        let moved = Entry {
            source_commit: "def".into(),
            ..e.clone()
        };
        let m = put(&moved, &out(TrustState::BuildFailed, None, false), 3, &p).unwrap();
        assert_eq!(m.verdict, TrustState::BuildFailed);
        assert_eq!(get(&moved, &p).unwrap().at_ms, 3);
        // an earlier failure is replaced by a newer one
        let m = put(
            &moved,
            &out(TrustState::SourceUnavailable, Some(Reason::GitOff), false),
            4,
            &p,
        );
        assert_eq!(m.unwrap().verdict, TrustState::SourceUnavailable);
    }

    #[test]
    fn parallel_writers_lose_no_record() {
        let (_d, p) = dir();
        std::thread::scope(|s| {
            for i in 0..8u8 {
                let p = &p;
                s.spawn(move || {
                    for _ in 0..5 {
                        let e = Entry {
                            program: AccountId([100 + i; 32]),
                            ..entry()
                        };
                        let o = out(TrustState::Match, None, false);
                        set_result_at(&cfg(1), &e, &o, 1, p).unwrap();
                    }
                });
            }
        });
        for i in 0..8u8 {
            let e = Entry {
                program: AccountId([100 + i; 32]),
                ..entry()
            };
            assert_eq!(get(&e, &p).unwrap().verdict, TrustState::Match, "{i}");
        }
        let left: Vec<_> = fs::read_dir(p.parent().unwrap())
            .unwrap()
            .map(|f| f.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".tmp"))
            .collect();
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    fn plain_match_keeps_elf_differs_and_replaces_image_id_differs() {
        let (_d, p) = dir();
        let e = entry();
        let plain = out(TrustState::Match, None, false);
        put(
            &e,
            &out(TrustState::Mismatch, Some(Reason::ElfDiffers), true),
            1,
            &p,
        );
        assert_eq!(put(&e, &plain, 2, &p), None);
        assert_eq!(get(&e, &p).unwrap().reason, Some(Reason::ElfDiffers));
        // the thin wrapper is a plain match too
        assert!(set_mark_at(&cfg(1), &e, 3, &p).is_err());
        // a match that compared the ELF does replace it
        assert!(put(&e, &out(TrustState::Match, None, true), 4, &p).is_some());
        put(
            &e,
            &out(TrustState::Mismatch, Some(Reason::ImageIdDiffers), false),
            5,
            &p,
        );
        assert_eq!(put(&e, &plain, 6, &p).unwrap().verdict, TrustState::Match);
    }

    #[test]
    fn unknown_verdict_and_reason_load_and_do_not_count() {
        let (_d, p) = dir();
        let e = entry();
        let rec = |verdict: &str, reason: &str| {
            format!(
                r#"{{"{}":{{"{}":{{"image_id":"{}","commit":"abc","builder":"b","at_ms":1,"claim":"{}","verdict":"{verdict}","subject":"{}","reason":"{reason}"}}}}}}"#,
                hex::encode([1u8; 32]),
                hex::encode(e.program.0),
                hex::encode(IMG),
                hex::encode(claim(&e)),
                hex::encode(claim(&e)),
            )
        };
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, rec("from-the-future", "image-id-differs")).unwrap();
        assert_eq!(get(&e, &p), None);
        assert_eq!(local_mark_at(&cfg(1), &e, IMG, &p).unwrap(), None);
        fs::write(&p, rec("mismatch", "from-the-future")).unwrap();
        let m = get(&e, &p).unwrap();
        assert_eq!(
            (m.verdict, m.reason),
            (TrustState::Mismatch, Some(Reason::Other))
        );
    }

    #[test]
    fn reason_sentences_are_short_ascii_and_free_of_paths() {
        for r in Reason::ALL {
            let t = r.text();
            assert!(t.len() <= 160 && t.is_ascii(), "{t}");
            for bad in ["/", "\\", "~", "Users", "home"] {
                assert!(!t.contains(bad), "{t} holds {bad}");
            }
            let n = r.name();
            assert!(
                n.len() <= 32
                    && n.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            );
            assert_eq!(serde_json::to_string(&r).unwrap(), format!("\"{n}\""));
        }
    }

    #[test]
    fn trust_state_table_and_result_json() {
        let (_d, p) = dir();
        let e = entry();
        let fresh = Some(Freshness::Fresh);
        assert_eq!(trust_state(fresh, None), TrustState::Unverified);
        for v in FOUR {
            let _ = fs::remove_file(&p);
            put(&e, &out(v, None, false), 1, &p);
            let m = get(&e, &p).unwrap();
            assert_eq!(trust_state(fresh, Some(&m)), v);
            assert_eq!(
                trust_state(Some(Freshness::Stale), Some(&m)),
                TrustState::Stale
            );
            assert_eq!(
                trust_state(Some(Freshness::NotAProgram), Some(&m)),
                TrustState::Unverified
            );
            assert_eq!(trust_state(None, Some(&m)), TrustState::Unverified);
        }
        assert_eq!(trust_state(Some(Freshness::Stale), None), TrustState::Stale);
        assert_eq!(trust_state(None, None), TrustState::Unverified);
        put(
            &e,
            &out(TrustState::Mismatch, Some(Reason::ElfDiffers), true),
            9,
            &p,
        );
        let j = result_json(&get(&e, &p).unwrap());
        assert_eq!(j.as_object().unwrap().len(), 9);
        assert_eq!(j["verdict"], "mismatch");
        assert_eq!(j["reason"], "elf-differs");
        assert_eq!(j["reason_text"], Reason::ElfDiffers.text());
        assert_eq!(j["rebuilt_image_id"], hex::encode([9; 32]));
        put(&e, &out(TrustState::Match, None, true), 10, &p);
        let j = result_json(&get(&e, &p).unwrap());
        assert!(j["reason"].is_null() && j["reason_text"].is_null());
    }

    #[test]
    fn results_recorded_outlives_counted() {
        let (_d, p) = dir();
        let e = entry();
        let r = Results::load_at(&cfg(1), &p).unwrap();
        assert!(!r.recorded(&e) && r.counted(&e, IMG).is_none());
        put(&e, &out(TrustState::Match, None, false), 1, &p);
        let r = Results::load_at(&cfg(1), &p).unwrap();
        assert!(r.recorded(&e) && r.counted(&e, IMG).is_some());
        // a wrong live image never counts
        assert!(r.recorded(&e) && r.counted(&e, [9; 32]).is_none());
        // moved claim
        let mut moved = e.clone();
        moved.source_commit = "def".into();
        assert!(r.recorded(&moved) && r.counted(&moved, IMG).is_none());
        // another registry sees nothing
        let other = Results::load_at(&cfg(2), &p).unwrap();
        assert!(!other.recorded(&e));
    }

    #[test]
    fn results_failed_run_lapses_on_moved_revision_but_stays_recorded() {
        let (_d, p) = dir();
        let e = entry();
        put(
            &e,
            &out(TrustState::BuildFailed, Some(Reason::LocalError), false),
            1,
            &p,
        );
        let mut moved = e.clone();
        moved.revision += 1;
        let r = Results::load_at(&cfg(1), &p).unwrap();
        assert!(r.counted(&e, IMG).is_some());
        assert!(r.recorded(&moved) && r.counted(&moved, IMG).is_none());
    }
}
