//! Reads that survive a dead sequencer: on an `Rpc` error, answer from the local index (ADR-21)
//! and say how old it is. Only network failures fall back; decode and config errors do not.

use crate::chain::Chain;
use crate::config::{Config, Id};
use crate::error::SdkError;
use crate::idl::{IdlStatus, fetch_idl};
use crate::index::{self, Index, cache_path, recheck_at, sync_at};
use crate::marks::{Results, TrustState, trust_state};
use crate::resolve::{Freshness, Resolved, resolve};
use crate::search::{Query, search};
use crate::storage::Blobs;
use registry_core::{Entry, Kind};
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

/// One list row: the entry and what this machine can say about it (ADR-28).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub entry: Entry,
    pub no_program: bool,
    /// `None`: the mark file could not be read, so no verdict is given.
    pub verdict: Option<TrustState>,
}

/// [`rows_at`] on the user's cache and mark files.
pub fn rows(
    chain: &impl Chain,
    cfg: &Config,
    full: bool,
    q: &Query,
) -> Result<(Vec<Row>, Source), SdkError> {
    rows_with(chain, cfg, full, q, &path(cfg)?, Results::load(cfg))
}

/// The list as rows with a verdict. A row with a record on file is read again from the chain
/// (2 reads) when the walk was live, so its verdict is checked against the live claim and image
/// id. A row with no record is `unverified` and costs nothing: the index alone never says `stale`.
/// On a cache answer no check ran and verdicts are as of the index.
pub fn rows_at(
    chain: &impl Chain,
    cfg: &Config,
    full: bool,
    q: &Query,
    index_path: &Path,
    marks_path: &Path,
) -> Result<(Vec<Row>, Source), SdkError> {
    rows_with(
        chain,
        cfg,
        full,
        q,
        index_path,
        Results::load_at(cfg, marks_path),
    )
}

fn rows_with(
    chain: &impl Chain,
    cfg: &Config,
    full: bool,
    q: &Query,
    index_path: &Path,
    results: Result<Results, SdkError>,
) -> Result<(Vec<Row>, Source), SdkError> {
    let (mut idx, src) = list_at(chain, cfg, full, index_path)?;
    let results = results.ok();
    if let (Some(r), Source::Live, false) = (&results, src, full) {
        let seqs: Vec<u64> = search(&idx, q)
            .iter()
            .filter(|h| r.recorded(h.entry))
            .map(|h| h.entry.seq)
            .collect();
        if !seqs.is_empty() {
            recheck_at(chain, cfg, &mut idx, &seqs, index_path)?;
        }
    }
    let rows = search(&idx, q)
        .into_iter()
        .map(|h| Row {
            entry: h.entry.clone(),
            no_program: h.no_program,
            verdict: results.as_ref().map(|r| match h.live_image_id {
                Some(live) if r.recorded(h.entry) => trust_state(
                    Some(freshness(h.entry, h.live_image_id)),
                    r.counted(h.entry, live),
                ),
                _ => TrustState::Unverified,
            }),
        })
        .collect();
    Ok((rows, src))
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

/// The entry's image id against the loader header's: no header, same, or moved.
fn freshness(entry: &Entry, live_image_id: Option<[u8; 32]>) -> Freshness {
    match live_image_id {
        None => Freshness::NotAProgram,
        Some(live) if live == entry.image_id => Freshness::Fresh,
        Some(_) => Freshness::Stale,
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
    let freshness = deployer.map(|i| freshness(&i.entry, i.live_image_id));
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

    // ---- rows (ADR-28) ----

    use crate::marks::{Outcome, Reason, set_result_at};
    use std::fs;

    /// MemChain that counts reads (root, entries, headers) and can go down as a whole.
    #[derive(Default)]
    struct Counting {
        inner: MemChain,
        root: Cell<u32>,
        entries: Cell<u32>,
        headers: Cell<u32>,
        down: Cell<bool>,
    }
    impl Chain for Counting {
        fn get_actor_state(&self, a: Id, p: Id) -> Result<Option<Vec<u8>>, ChainError> {
            let c = if p == LOADER_ID {
                &self.headers
            } else if a == root_addr(&AccountId(REG)).0 {
                &self.root
            } else {
                &self.entries
            };
            c.set(c.get() + 1);
            if self.down.get() {
                return Err(ChainError("down".into()));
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
    impl Counting {
        fn reset(&self) -> (u32, u32, u32) {
            (self.root.take(), self.entries.take(), self.headers.take())
        }
    }

    fn addr(seq: u64) -> Id {
        [100 + seq as u8; 32]
    }

    /// A deployer entry at `addr(seq)`; image id `[seq + 10; 32]`.
    fn ent(seq: u64) -> Entry {
        Entry {
            layout: LAYOUT,
            kind: Kind::Deployer,
            program: AccountId(addr(seq)),
            image_id: [seq as u8 + 10; 32],
            author: AccountId([6; 32]),
            name: format!("p{seq}"),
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
                builder: String::new(),
                manifest_path: String::new(),
                bin: String::new(),
                features: String::new(),
                locked: true,
            },
            registered_at_ms: 1,
            updated_at_ms: 1,
            revision: 0,
            seq,
            prev_global: seq.checked_sub(1).map(|s| AccountId(addr(s))),
            prev_by_author: None,
            prev_third_party: None,
        }
    }

    fn put_entry(c: &MemChain, at: Id, e: Entry) {
        let state = match e.kind {
            Kind::Deployer => State::Account(AccountRecord {
                layout: LAYOUT,
                canonical: Some(e),
                tp_head: None,
                tp_count: 0,
                author_head: None,
                author_count: 0,
            }),
            Kind::ThirdParty => State::ThirdParty(e),
        };
        c.set_state(at, REG, encode_record(&state));
    }

    fn put_header(c: &MemChain, program: Id, image: u8) {
        c.set_state(
            program,
            LOADER_ID,
            encode_header(&Header {
                image_id: [image; 32],
                first_segment: [1; 32],
                immutable: false,
            }),
        );
    }

    /// Entries 0..n, each program's header agreeing with its entry.
    fn plant_n(c: &MemChain, n: u64) {
        for s in 0..n {
            put_entry(c, addr(s), ent(s));
            put_header(c, addr(s), s as u8 + 10);
        }
        let root = Root {
            layout: LAYOUT,
            head: n.checked_sub(1).map(|s| AccountId(addr(s))),
            count: n,
        };
        c.set_state(
            root_addr(&AccountId(REG)).0,
            REG,
            encode_record(&State::Root(root)),
        );
    }

    struct Fx {
        _d: tempfile::TempDir,
        idx: PathBuf,
        marks: PathBuf,
        c: Counting,
    }

    fn fx(n: u64) -> Fx {
        let d = tempfile::tempdir().unwrap();
        let (idx, marks) = (d.path().join("idx.json"), d.path().join("verified.json"));
        let c = Counting::default();
        plant_n(&c.inner, n);
        Fx {
            _d: d,
            idx,
            marks,
            c,
        }
    }

    impl Fx {
        fn rows(&self, q: &Query) -> (Vec<Row>, Source) {
            rows_at(&self.c, &cfg(), false, q, &self.idx, &self.marks).unwrap()
        }
        fn record(&self, e: &Entry, verdict: TrustState) {
            let o = Outcome {
                verdict,
                reason: (verdict == TrustState::Mismatch).then_some(Reason::ImageIdDiffers),
                rebuilt_image_id: None,
                elf: false,
            };
            set_result_at(&cfg(), e, &o, 1, &self.marks).unwrap();
        }
    }

    fn verdicts(rows: &[Row]) -> Vec<(u64, Option<TrustState>)> {
        let mut v: Vec<_> = rows.iter().map(|r| (r.entry.seq, r.verdict)).collect();
        v.sort_by_key(|(s, _)| *s);
        v
    }

    #[test]
    fn rows_say_match_mismatch_unverified() {
        let f = fx(3);
        f.record(&ent(0), TrustState::Match);
        f.record(&ent(1), TrustState::Mismatch);
        let (rows, src) = f.rows(&Query::default());
        assert_eq!(src, Source::Live);
        assert_eq!(
            verdicts(&rows),
            vec![
                (0, Some(TrustState::Match)),
                (1, Some(TrustState::Mismatch)),
                (2, Some(TrustState::Unverified)),
            ]
        );
    }

    #[test]
    fn a_changed_claim_is_not_a_false_match() {
        let f = fx(3);
        f.rows(&Query::default()); // index holds version 1.0.0
        f.record(&ent(1), TrustState::Match);
        let mut e = ent(1);
        e.version = "2.0.0".into();
        e.image_id = [99; 32];
        e.revision = 1;
        put_entry(&f.c.inner, addr(1), e);
        put_header(&f.c.inner, addr(1), 99);
        let (rows, _) = f.rows(&Query::default());
        let r = rows.iter().find(|r| r.entry.seq == 1).unwrap();
        assert_eq!(
            (r.verdict, r.entry.version.as_str()),
            (Some(TrustState::Unverified), "2.0.0")
        );
    }

    #[test]
    fn a_moved_header_is_stale_for_a_recorded_row() {
        let f = fx(3);
        f.rows(&Query::default());
        f.record(&ent(0), TrustState::Match);
        put_header(&f.c.inner, addr(0), 88);
        let (rows, _) = f.rows(&Query::default());
        assert_eq!(
            verdicts(&rows),
            vec![
                (0, Some(TrustState::Stale)),
                (1, Some(TrustState::Unverified)),
                (2, Some(TrustState::Unverified)),
            ]
        );
    }

    #[test]
    fn a_moved_header_on_a_row_with_no_record_is_unverified_and_free() {
        let f = fx(3);
        f.rows(&Query::default());
        f.c.reset();
        f.rows(&Query::default());
        let base = f.c.reset();
        put_header(&f.c.inner, addr(2), 88);
        let (rows, _) = f.rows(&Query::default());
        assert!(
            rows.iter()
                .all(|r| r.verdict == Some(TrustState::Unverified))
        );
        assert_eq!(f.c.reset(), base); // 0 entry reads and 0 header reads beyond the sync
    }

    #[test]
    fn k_recorded_rows_add_two_reads_each() {
        let f = fx(5);
        f.rows(&Query::default());
        f.c.reset();
        f.rows(&Query::default());
        let base = f.c.reset();
        f.record(&ent(0), TrustState::Match);
        f.record(&ent(1), TrustState::Mismatch);
        f.rows(&Query::default());
        assert_eq!(f.c.reset(), (base.0, base.1 + 2, base.2 + 2));
        // a query that returns neither recorded row reads nothing more
        let q = Query {
            name: Some("p4".into()),
            ..Query::default()
        };
        let (rows, _) = f.rows(&q);
        assert_eq!(verdicts(&rows), vec![(4, Some(TrustState::Unverified))]);
        assert_eq!(f.c.reset(), base);
    }

    #[test]
    fn rows_from_the_cache_are_as_of_the_index() {
        let f = fx(3);
        f.rows(&Query::default());
        f.record(&ent(0), TrustState::Match);
        f.c.down.set(true);
        f.c.reset();
        let (rows, src) = f.rows(&Query::default());
        assert!(matches!(src, Source::Cache { .. }));
        assert_eq!(rows.len(), 3);
        assert_eq!(
            rows.iter().find(|r| r.entry.seq == 0).unwrap().verdict,
            Some(TrustState::Match)
        );
        let (_, entries, headers) = f.c.reset();
        assert_eq!((entries, headers), (0, 0)); // no recheck
    }

    #[test]
    fn a_mark_file_that_is_not_json_gives_no_verdict() {
        let f = fx(2);
        fs::write(&f.marks, "not json").unwrap();
        let (rows, src) = f.rows(&Query::default());
        assert_eq!((rows.len(), src), (2, Source::Live));
        assert!(rows.iter().all(|r| r.verdict.is_none()));
    }

    #[test]
    fn a_third_party_row_is_checked_under_its_own_key() {
        let f = fx(1);
        // third-party entry about program 0, at its own address
        let mut tp = ent(1);
        tp.kind = Kind::ThirdParty;
        tp.program = AccountId(addr(0));
        tp.image_id = ent(0).image_id;
        tp.author = AccountId([7; 32]);
        tp.prev_global = Some(AccountId(addr(0)));
        put_entry(&f.c.inner, addr(1), tp.clone());
        f.c.inner.set_state(
            root_addr(&AccountId(REG)).0,
            REG,
            encode_record(&State::Root(Root {
                layout: LAYOUT,
                head: Some(AccountId(addr(1))),
                count: 2,
            })),
        );
        f.record(&tp, TrustState::Match);
        f.record(&ent(0), TrustState::Mismatch);
        let (rows, _) = f.rows(&Query::default());
        assert_eq!(
            verdicts(&rows),
            vec![
                (0, Some(TrustState::Mismatch)),
                (1, Some(TrustState::Match))
            ]
        );
    }
}
