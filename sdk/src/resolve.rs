//! `resolve`: everything the registry and the loader say about one program, from live state.
//!
//! Reads `(P, registry)` for the deployer entry and third-party count, and `(P, loader)` for the
//! header. Nothing is cached here (ADR-20: `resolve` always reads live state).

use crate::chain::{Chain, ChainError};
use crate::config::{Config, Id};
use crate::loader::read_header;
use registry_core::{AccountId, DecodeError, Entry, Kind, State, decode_record};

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
}

#[derive(Debug)]
pub enum ResolveError {
    Chain(ChainError),
    Decode(DecodeError),
    /// The registry account at `(P, registry)` holds another record kind.
    WrongRecord,
}

impl From<ChainError> for ResolveError {
    fn from(e: ChainError) -> Self {
        Self::Chain(e)
    }
}
impl From<DecodeError> for ResolveError {
    fn from(e: DecodeError) -> Self {
        Self::Decode(e)
    }
}
impl std::fmt::Display for ResolveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Chain(e) => e.fmt(f),
            Self::Decode(e) => e.fmt(f),
            Self::WrongRecord => f.write_str("registry account holds an unexpected record"),
        }
    }
}
impl std::error::Error for ResolveError {}

pub fn resolve(chain: &impl Chain, cfg: &Config, program: Id) -> Result<Resolved, ResolveError> {
    let (entry, third_party_count) = match chain.get_actor_state(program, cfg.registry_id)? {
        None => (None, 0),
        Some(b) => match decode_record(&b)? {
            State::Account(a) => (a.canonical, a.tp_count),
            _ => return Err(ResolveError::WrongRecord),
        },
    };
    debug_assert!(entry.as_ref().is_none_or(|e| e.program == AccountId(program)));
    let header = read_header(chain, program)?;
    let freshness = match (&header, &entry) {
        (None, _) => Some(Freshness::NotAProgram),
        (Some(_), None) => None,
        (Some(h), Some(e)) => Some(if h.image_id == e.image_id { Freshness::Fresh } else { Freshness::Stale }),
    };
    Ok(Resolved {
        kind: entry.as_ref().map(|e| e.kind),
        entry,
        freshness,
        third_party_count,
        header_immutable: header.is_some_and(|h| h.immutable),
    })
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
        Config { registry_id: REG, ..Config::default() }
    }

    fn entry(image: [u8; 32]) -> Entry {
        Entry {
            layout: LAYOUT, kind: Kind::Deployer, program: AccountId(P), image_id: image, author: AccountId([6; 32]),
            name: "counter".into(), version: "1.0.0".into(), author_label: "a".into(), description: "d".into(),
            tags: vec![], idl_cid: String::new(), idl_sha256: [0; 32], source_url: String::new(),
            source_commit: String::new(), source_cid: None, source_sha256: None,
            build: BuildConfig { builder: String::new(), manifest_path: String::new(), bin: String::new(), features: String::new(), locked: true },
            registered_at_ms: 1, updated_at_ms: 1, revision: 0, seq: 0,
            prev_global: None, prev_by_author: None, prev_third_party: None,
        }
    }

    fn plant_entry(c: &MemChain, e: Option<Entry>, tp_count: u32) {
        let a = AccountRecord { layout: LAYOUT, canonical: e, tp_head: None, tp_count, author_head: None, author_count: 0 };
        c.set_state(P, REG, encode_record(&State::Account(a)));
    }

    fn plant_header(c: &MemChain, image: [u8; 32], immutable: bool) {
        c.set_state(P, LOADER_ID, encode_header(&Header { image_id: image, first_segment: [1; 32], immutable }));
    }

    #[test]
    fn registered_and_fresh() {
        let c = MemChain::default();
        plant_entry(&c, Some(entry([2; 32])), 3);
        plant_header(&c, [2; 32], true);
        let r = resolve(&c, &cfg(), P).unwrap();
        assert_eq!(r.entry, Some(entry([2; 32])));
        assert_eq!((r.kind, r.freshness, r.third_party_count, r.header_immutable), (Some(Kind::Deployer), Some(Freshness::Fresh), 3, true));
    }

    #[test]
    fn repointed_header_is_stale() {
        let c = MemChain::default();
        plant_entry(&c, Some(entry([2; 32])), 0);
        plant_header(&c, [3; 32], false);
        let r = resolve(&c, &cfg(), P).unwrap();
        assert_eq!((r.freshness, r.header_immutable), (Some(Freshness::Stale), false));
    }

    #[test]
    fn no_header_is_not_a_program() {
        let c = MemChain::default();
        plant_entry(&c, Some(entry([2; 32])), 0);
        assert_eq!(resolve(&c, &cfg(), P).unwrap().freshness, Some(Freshness::NotAProgram));
        // a segment account is not a header either
        c.set_state(P, LOADER_ID, vec![1, 0, 0, 0, 0, 0]);
        assert_eq!(resolve(&c, &cfg(), P).unwrap().freshness, Some(Freshness::NotAProgram));
    }

    #[test]
    fn unregistered_program_has_no_entry() {
        let c = MemChain::default();
        plant_header(&c, [2; 32], true);
        let r = resolve(&c, &cfg(), P).unwrap();
        assert_eq!((r.entry, r.kind, r.freshness, r.third_party_count, r.header_immutable), (None, None, None, 0, true));
        // third-party entries only, no deployer entry
        plant_entry(&c, None, 2);
        let r = resolve(&c, &cfg(), P).unwrap();
        assert_eq!((r.entry, r.third_party_count), (None, 2));
    }

    #[test]
    fn bad_registry_state_is_an_error_not_a_panic() {
        let c = MemChain::default();
        c.set_state(P, REG, vec![0, 9, 9]); // unsupported layout
        assert!(matches!(resolve(&c, &cfg(), P), Err(ResolveError::Decode(DecodeError::UnsupportedLayout(9)))));
        let root = State::Root(registry_core::Root { layout: LAYOUT, head: None, count: 0 });
        c.set_state(P, REG, encode_record(&root));
        assert!(matches!(resolve(&c, &cfg(), P), Err(ResolveError::WrongRecord)));
    }
}
