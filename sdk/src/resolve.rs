//! `resolve`: everything the registry and the loader say about one program, from live state.
//!
//! Reads `(P, registry)` for the deployer entry and third-party count, and `(P, loader)` for the
//! header. Nothing is cached here (ADR-20: `resolve` always reads live state).

use crate::chain::Chain;
use crate::config::{Config, Id};
use crate::error::SdkError;
use crate::idl::{IdlStatus, fetch_idl};
use crate::loader::read_header;
use crate::marks::{Mark, TrustState, trust_state};
use crate::storage::Blobs;
use registry_core::{AccountId, DecodeError, Entry, Kind, State, decode_record};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    /// The loader header's image id equals the entry's.
    Fresh,
    /// The header was repointed after the entry was written.
    Stale,
    /// No loader header at `P`: the account holds no program.
    NotAProgram,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    /// The deployer entry, if `P` is registered.
    pub entry: Option<Entry>,
    pub kind: Option<Kind>,
    /// `None` when there is a header but no entry to compare it with.
    pub freshness: Option<Freshness>,
    pub third_party_count: u32,
    /// False when there is no header.
    pub header_immutable: bool,
    /// The registry account holds a layout this client does not read, older or newer (entry is `None`).
    pub unsupported_layout: Option<u8>,
    /// The IDL behind the entry, or why it is not there. Never fails the lookup. `NotConfigured` when there is no entry.
    pub idl: IdlStatus,
}

/// The wire name of a kind.
pub fn kind_name(k: Kind) -> &'static str {
    match k {
        Kind::Deployer => "deployer",
        Kind::ThirdParty => "third-party",
    }
}

/// The wire name of a freshness (`unknown` when there is a header but no entry).
pub fn freshness_name(f: Option<Freshness>) -> &'static str {
    match f {
        Some(Freshness::Fresh) => "fresh",
        Some(Freshness::Stale) => "stale",
        Some(Freshness::NotAProgram) => "no-program",
        None => "unknown",
    }
}

/// One line of facts for a UI to show as is (ADR-24). Facts only, never a score.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Label {
    pub text: String,
    /// `deployer`, `third-party` or `unregistered`.
    pub kind: &'static str,
    pub freshness: &'static str,
    /// The trust state (ADR-26), one of `match`, `mismatch`, `stale`, `build-failed`,
    /// `source-unavailable`, `unverified`. A fact about this machine, never about anyone else's.
    pub verdict: &'static str,
    /// A local verify match is on file for this entry (ADR-19): `verdict == "match"` only.
    pub verified: bool,
}

impl Resolved {
    /// `result` is the record [`crate::marks::result_for`] returned; the one [`trust_state`] decides what it means.
    pub fn label(&self, result: Option<&Mark>) -> Label {
        let kind = self.kind.map_or("unregistered", kind_name);
        let freshness = freshness_name(self.freshness);
        let state = trust_state(self.freshness, result);
        let who = self.entry.as_ref().map_or_else(
            || "unregistered program".to_string(),
            |e| format!("{} {} by {}", e.name, e.version, e.author_label),
        );
        let mut parts = vec![who, kind.to_string(), freshness.to_string()];
        if self.header_immutable {
            parts.push("immutable".into());
        }
        parts.push(
            match state {
                TrustState::Match => "verified on this machine",
                TrustState::Mismatch => "rebuild did not match on this machine",
                TrustState::BuildFailed => "rebuild failed on this machine",
                TrustState::SourceUnavailable => "source not available on this machine",
                TrustState::Stale | TrustState::Unverified => "not verified on this machine",
            }
            .into(),
        );
        Label {
            text: parts.join(" | "),
            kind,
            freshness,
            verdict: state.name(),
            verified: state == TrustState::Match,
        }
    }
}

/// `blobs` is the user's storage client; `None` still serves an IDL that is in the blob cache.
pub fn resolve(
    chain: &impl Chain,
    blobs: Option<&dyn Blobs>,
    cfg: &Config,
    program: Id,
) -> Result<Resolved, SdkError> {
    let mut unsupported_layout = None;
    let (entry, third_party_count) = match chain.get_actor_state(program, cfg.registry_id)? {
        None => (None, 0),
        Some(b) => match decode_record(&b) {
            Ok(State::Account(a)) => (a.canonical, a.tp_count),
            Ok(_) => {
                return Err(SdkError::Decode(
                    "registry account holds an unexpected record".into(),
                ));
            }
            // A newer layout is a fact about the program, not a failure.
            Err(DecodeError::UnsupportedLayout(n)) => {
                unsupported_layout = Some(n);
                (None, 0)
            }
            Err(e) => return Err(e.into()),
        },
    };
    debug_assert!(
        entry
            .as_ref()
            .is_none_or(|e| e.program == AccountId(program))
    );
    let header = read_header(chain, program)?;
    let freshness = match (&header, &entry) {
        (None, _) => Some(Freshness::NotAProgram),
        (Some(_), None) => None,
        (Some(h), Some(e)) => Some(if h.image_id == e.image_id {
            Freshness::Fresh
        } else {
            Freshness::Stale
        }),
    };
    let idl = entry
        .as_ref()
        .map_or(IdlStatus::NotConfigured, |e| fetch_idl(blobs, e));
    Ok(Resolved {
        kind: entry.as_ref().map(|e| e.kind),
        idl,
        entry,
        freshness,
        third_party_count,
        header_immutable: header.is_some_and(|h| h.immutable),
        unsupported_layout,
    })
}

#[cfg(test)]
mod label_tests {
    use super::*;

    fn r(freshness: Option<Freshness>, kind: Option<Kind>, immutable: bool) -> Resolved {
        Resolved {
            entry: None,
            kind,
            freshness,
            third_party_count: 0,
            header_immutable: immutable,
            unsupported_layout: None,
            idl: IdlStatus::NotConfigured,
        }
    }

    fn mark(verdict: TrustState) -> Mark {
        serde_json::from_value(serde_json::json!({
            "image_id": "", "commit": "", "builder": "", "at_ms": 0, "claim": "", "verdict": verdict.name(),
        }))
        .unwrap()
    }

    #[test]
    fn label_states_facts_and_verified_needs_fresh() {
        let m = mark(TrustState::Match);
        let l = r(Some(Freshness::NotAProgram), None, false).label(Some(&m));
        assert_eq!(
            (l.kind, l.freshness, l.verdict, l.verified),
            ("unregistered", "no-program", "unverified", false)
        );
        assert!(
            l.text
                .starts_with("unregistered program | unregistered | no-program")
        );
        let l = r(Some(Freshness::Stale), Some(Kind::Deployer), true).label(Some(&m));
        assert!(
            !l.verified
                && l.text.contains("immutable")
                && l.text.ends_with("not verified on this machine")
        );
        assert!(
            r(Some(Freshness::Fresh), Some(Kind::ThirdParty), false)
                .label(Some(&m))
                .verified
        );
    }

    #[test]
    fn label_has_six_states_and_only_a_match_is_verified() {
        let fresh = r(Some(Freshness::Fresh), Some(Kind::Deployer), false);
        let cases = [
            (Some(TrustState::Match), "match", "verified on this machine"),
            (
                Some(TrustState::Mismatch),
                "mismatch",
                "rebuild did not match on this machine",
            ),
            (
                Some(TrustState::BuildFailed),
                "build-failed",
                "rebuild failed on this machine",
            ),
            (
                Some(TrustState::SourceUnavailable),
                "source-unavailable",
                "source not available on this machine",
            ),
            (None, "unverified", "not verified on this machine"),
        ];
        for (v, name, tail) in cases {
            let m = v.map(mark);
            let l = fresh.label(m.as_ref());
            assert_eq!((l.verdict, l.verified), (name, name == "match"));
            assert!(l.text.ends_with(tail), "{}", l.text);
        }
        // stale wins over a match on file
        let stale = r(Some(Freshness::Stale), Some(Kind::Deployer), false);
        let l = stale.label(Some(&mark(TrustState::Match)));
        assert_eq!((l.verdict, l.verified), ("stale", false));
        assert!(l.text.ends_with("not verified on this machine"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::MemChain;
    use crate::loader::{Header, LOADER_ID, encode_header};
    use registry_core::{AccountRecord, BuildConfig, LAYOUT, encode_record};

    const P: Id = [5; 32];
    const REG: Id = [9; 32];

    fn cfg() -> Config {
        Config {
            registry_id: REG,
            ..Config::default()
        }
    }

    fn entry(image: [u8; 32]) -> Entry {
        Entry {
            layout: LAYOUT,
            kind: Kind::Deployer,
            program: AccountId(P),
            image_id: image,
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
            source_commit: String::new(),
            source_cid: None,
            source_sha256: None,
            build: BuildConfig {
                builder: String::new(),
                manifest_path: String::new(),
                bin: String::new(),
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

    fn plant_entry(c: &MemChain, e: Option<Entry>, tp_count: u32) {
        let a = AccountRecord {
            layout: LAYOUT,
            canonical: e,
            tp_head: None,
            tp_count,
            author_head: None,
            author_count: 0,
        };
        c.set_state(P, REG, encode_record(&State::Account(a)));
    }

    fn plant_header(c: &MemChain, image: [u8; 32], immutable: bool) {
        c.set_state(
            P,
            LOADER_ID,
            encode_header(&Header {
                image_id: image,
                first_segment: [1; 32],
                immutable,
            }),
        );
    }

    #[test]
    fn registered_and_fresh() {
        let c = MemChain::default();
        plant_entry(&c, Some(entry([2; 32])), 3);
        plant_header(&c, [2; 32], true);
        let r = resolve(&c, None, &cfg(), P).unwrap();
        assert_eq!(r.entry, Some(entry([2; 32])));
        assert_eq!(
            (r.kind, r.freshness, r.third_party_count, r.header_immutable),
            (Some(Kind::Deployer), Some(Freshness::Fresh), 3, true)
        );
    }

    #[test]
    fn repointed_header_is_stale() {
        let c = MemChain::default();
        plant_entry(&c, Some(entry([2; 32])), 0);
        plant_header(&c, [3; 32], false);
        let r = resolve(&c, None, &cfg(), P).unwrap();
        assert_eq!(
            (r.freshness, r.header_immutable),
            (Some(Freshness::Stale), false)
        );
    }

    #[test]
    fn no_header_is_not_a_program() {
        let c = MemChain::default();
        plant_entry(&c, Some(entry([2; 32])), 0);
        assert_eq!(
            resolve(&c, None, &cfg(), P).unwrap().freshness,
            Some(Freshness::NotAProgram)
        );
        // a segment account is not a header either
        c.set_state(P, LOADER_ID, vec![1, 0, 0, 0, 0, 0]);
        assert_eq!(
            resolve(&c, None, &cfg(), P).unwrap().freshness,
            Some(Freshness::NotAProgram)
        );
    }

    #[test]
    fn unregistered_program_has_no_entry() {
        let c = MemChain::default();
        plant_header(&c, [2; 32], true);
        let r = resolve(&c, None, &cfg(), P).unwrap();
        assert_eq!(
            (
                r.entry,
                r.kind,
                r.freshness,
                r.third_party_count,
                r.header_immutable
            ),
            (None, None, None, 0, true)
        );
        // third-party entries only, no deployer entry
        plant_entry(&c, None, 2);
        let r = resolve(&c, None, &cfg(), P).unwrap();
        assert_eq!((r.entry, r.third_party_count), (None, 2));
    }

    #[test]
    fn unsupported_layout_is_not_an_error() {
        let c = MemChain::default();
        c.set_state(P, REG, vec![0, 9, 9]);
        plant_header(&c, [2; 32], true);
        let r = resolve(&c, None, &cfg(), P).unwrap();
        assert_eq!(
            (
                r.entry,
                r.unsupported_layout,
                r.freshness,
                r.header_immutable
            ),
            (None, Some(9), None, true)
        );
    }

    #[test]
    fn bad_registry_state_is_an_error_not_a_panic() {
        let c = MemChain::default();
        c.set_state(P, REG, vec![0, 9, 9]); // unsupported layout
        let root = State::Root(registry_core::Root {
            layout: LAYOUT,
            head: None,
            count: 0,
        });
        c.set_state(P, REG, encode_record(&root));
        assert!(matches!(
            resolve(&c, None, &cfg(), P),
            Err(SdkError::Decode(_))
        ));
    }

    #[test]
    fn idl_never_fails_the_lookup() {
        use crate::{IdlStatus, storage::MemBlobs};
        let c = MemChain::default();
        // a hash no cache holds: with no storage the entry still resolves, the IDL says why not
        let e = Entry {
            idl_cid: "cid".into(),
            idl_sha256: [0xA5; 32],
            ..entry([2; 32])
        };
        plant_entry(&c, Some(e.clone()), 0);
        plant_header(&c, [2; 32], true);
        let r = resolve(&c, None, &cfg(), P).unwrap();
        assert_eq!((r.entry, r.idl), (Some(e), IdlStatus::NotConfigured));
        // storage that has nothing: still not an error
        let r = resolve(&c, Some(&MemBlobs::default()), &cfg(), P).unwrap();
        assert!(matches!(r.idl, IdlStatus::Unresolvable(_)));
    }
}
