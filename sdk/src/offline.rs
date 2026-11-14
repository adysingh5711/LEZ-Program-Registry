//! Reads that survive a dead sequencer: on an `Rpc` error, answer from the local index (ADR-21)
//! and say how old it is. Only network failures fall back; decode and config errors do not.

use crate::chain::Chain;
use crate::config::{Config, Id};
use crate::error::SdkError;
use crate::idl::{IdlStatus, fetch_idl};
use crate::index::{self, Index, cache_path, sync_at};
use crate::resolve::{Freshness, Resolved, resolve};
use crate::storage::Blobs;
use registry_core::Kind;
use std::env;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Live,
    /// From the local index, last synced `age_secs` ago.
    Cache {
        age_secs: u64,
    },
}

fn path(cfg: &Config) -> Result<PathBuf, SdkError> {
    cache_path(cfg, env::var("XDG_CACHE_HOME").ok(), env::var("HOME").ok())
        .ok_or_else(|| SdkError::Config("no cache directory: set XDG_CACHE_HOME or HOME".into()))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The index when one was ever synced; otherwise the original error is the honest answer.
fn cached(path: &Path, err: SdkError) -> Result<(Index, Source), SdkError> {
    let idx = index::load(path);
    if idx.synced_at == 0 {
        return Err(err);
    }
    let age_secs = now().saturating_sub(idx.synced_at);
    Ok((idx, Source::Cache { age_secs }))
}

pub fn list(chain: &impl Chain, cfg: &Config, full: bool) -> Result<(Index, Source), SdkError> {
    list_at(chain, cfg, full, &path(cfg)?)
}

pub fn list_at(
    chain: &impl Chain,
    cfg: &Config,
    full: bool,
    path: &Path,
) -> Result<(Index, Source), SdkError> {
    match sync_at(chain, cfg, full, path) {
        Ok(i) => Ok((i, Source::Live)),
        Err(e @ SdkError::Rpc(_)) => cached(path, e),
        Err(e) => Err(e),
    }
}

pub fn resolve_or_cache(
    chain: &impl Chain,
    blobs: Option<&dyn Blobs>,
    cfg: &Config,
    program: Id,
) -> Result<(Resolved, Source), SdkError> {
    resolve_or_cache_at(chain, blobs, cfg, program, &path(cfg)?)
}

pub fn resolve_or_cache_at(
    chain: &impl Chain,
    blobs: Option<&dyn Blobs>,
    cfg: &Config,
    program: Id,
    path: &Path,
) -> Result<(Resolved, Source), SdkError> {
    match resolve(chain, blobs, cfg, program) {
        Ok(r) => Ok((r, Source::Live)),
        Err(e @ SdkError::Rpc(_)) => {
            let (idx, src) = cached(path, e)?;
            Ok((from_index(&idx, blobs, program), src))
        }
        Err(e) => Err(e),
    }
}

/// What the index knew at sync time. The header's immutability is not stored, so it reads false.
fn from_index(idx: &Index, blobs: Option<&dyn Blobs>, program: Id) -> Resolved {
    let mine = || {
        idx.entries
            .values()
            .filter(|i| i.entry.program.0 == program)
    };
    let deployer = mine().find(|i| i.entry.kind == Kind::Deployer);
    let freshness = deployer.map(|i| match i.live_image_id {
        None => Freshness::NotAProgram,
        Some(live) if live == i.entry.image_id => Freshness::Fresh,
        Some(_) => Freshness::Stale,
    });
    Resolved {
        idl: deployer.map_or(IdlStatus::NotConfigured, |i| fetch_idl(blobs, &i.entry)),
        entry: deployer.map(|i| i.entry.clone()),
        kind: deployer.map(|i| i.entry.kind),
        freshness,
        third_party_count: mine().filter(|i| i.entry.kind == Kind::ThirdParty).count() as u32,
        header_immutable: false,
        unsupported_layout: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::{ChainError, MemChain, TxHash, TxStatus};
    use crate::loader::{Header, LOADER_ID, encode_header};
    use registry_core::{
        AccountId, AccountRecord, BuildConfig, Entry, LAYOUT, Root, State, encode_record,
        handler::root_addr,
    };
    use sequencer_service_protocol::LeeTransaction;
    use std::cell::Cell;
    use std::time::Duration;

    const REG: Id = [9; 32];
    const P: Id = [5; 32];

    fn cfg() -> Config {
        Config {
            registry_id: REG,
            ..Config::default()
        }
    }

    /// MemChain that fails every read once `down` is set.
    #[derive(Default)]
    struct Flaky {
        inner: MemChain,
        down: Cell<bool>,
    }
    impl Chain for Flaky {
        fn get_actor_state(&self, a: Id, p: Id) -> Result<Option<Vec<u8>>, ChainError> {
            if self.down.get() {
                return Err(ChainError("connection refused".into()));
            }
            self.inner.get_actor_state(a, p)
        }
        fn send(&self, tx: &LeeTransaction) -> Result<TxHash, ChainError> {
            self.inner.send(tx)
        }
        fn wait(&self, h: TxHash, t: Duration) -> Result<TxStatus, ChainError> {
            self.inner.wait(h, t)
        }
    }

    fn plant(c: &MemChain) {
        let entry = Entry {
            layout: LAYOUT,
            kind: Kind::Deployer,
            program: AccountId(P),
            image_id: [2; 32],
            author: AccountId([6; 32]),
            name: "counter".into(),
            version: "1.0.0".into(),
            author_label: "a".into(),
            description: "d".into(),
            tags: vec![],
            idl_cid: String::new(),
            idl_sha256: [0; 32],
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
        };
        let acct = AccountRecord {
            layout: LAYOUT,
            canonical: Some(entry),
            tp_head: None,
            tp_count: 0,
            author_head: None,
            author_count: 0,
        };
        c.set_state(P, REG, encode_record(&State::Account(acct)));
        c.set_state(
            P,
            LOADER_ID,
            encode_header(&Header {
                image_id: [2; 32],
                first_segment: [1; 32],
                immutable: true,
            }),
        );
        let root = Root {
            layout: LAYOUT,
            head: Some(AccountId(P)),
            count: 1,
        };
        c.set_state(
            root_addr(&AccountId(REG)).0,
            REG,
            encode_record(&State::Root(root)),
        );
    }

    #[test]
    fn offline_reads_come_from_the_index_with_an_age() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("idx.json");
        let c = Flaky::default();
        plant(&c.inner);

        let (idx, src) = list_at(&c, &cfg(), false, &path).unwrap();
        assert_eq!((idx.entries.len(), src), (1, Source::Live));
        assert_eq!(
            resolve_or_cache_at(&c, None, &cfg(), P, &path).unwrap().1,
            Source::Live
        );

        c.down.set(true);
        let (idx, src) = list_at(&c, &cfg(), false, &path).unwrap();
        assert_eq!(idx.entries.len(), 1);
        assert!(matches!(src, Source::Cache { age_secs } if age_secs < 60));
        let (r, src) = resolve_or_cache_at(&c, None, &cfg(), P, &path).unwrap();
        assert!(matches!(src, Source::Cache { .. }));
        assert_eq!(r.entry.unwrap().name, "counter");
        assert_eq!(
            (r.kind, r.freshness),
            (Some(Kind::Deployer), Some(Freshness::Fresh))
        );
    }

    #[test]
    fn offline_without_a_cache_is_the_rpc_error() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("none.json");
        let c = Flaky::default();
        c.down.set(true);
        assert!(matches!(
            list_at(&c, &cfg(), false, &path),
            Err(SdkError::Rpc(_))
        ));
        assert!(matches!(
            resolve_or_cache_at(&c, None, &cfg(), P, &path),
            Err(SdkError::Rpc(_))
        ));
    }

    #[test]
    fn offline_does_not_hide_decode_errors() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("idx.json");
        let c = Flaky::default();
        plant(&c.inner);
        list_at(&c, &cfg(), false, &path).unwrap();
        // a registry account holding the root record is a decode error, not an outage
        let root = State::Root(Root {
            layout: LAYOUT,
            head: None,
            count: 0,
        });
        c.inner.set_state(P, REG, encode_record(&root));
        assert!(matches!(
            resolve_or_cache_at(&c, None, &cfg(), P, &path),
            Err(SdkError::Decode(_))
        ));
    }
}
