//! Enumerate every entry from Root and keep them in a local cache file (ADR-21).
//!
//! No indexer service: the walk follows `prev_global` from Root's head. An incremental sync reads
//! only the entries added since the last one; `full` re-reads all. `resolve` never uses this
//! cache, so an update to an old entry shows there at once and here after `full`.

use crate::chain::Chain;
use crate::config::{Config, Id};
use crate::error::SdkError;
use crate::loader::read_header;
use registry_core::{AccountId, Entry, LAYOUT, State, decode_record, handler::root_addr};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{env, fs};

/// One entry of the global list, with what the loader said about its program at sync time (ADR-20).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Indexed {
    pub entry: Entry,
    /// Where the entry lives: the program account for a deployer entry, a PDA for a third-party one.
    pub addr: Id,
    /// The program account held a loader header at sync time.
    pub has_program: bool,
    /// The header's image id at sync time.
    pub live_image_id: Option<[u8; 32]>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Index {
    /// Unix seconds of the last sync.
    pub synced_at: u64,
    /// Keyed and ordered by `seq`.
    pub entries: BTreeMap<u64, Indexed>,
}

/// Sync against the user's cache directory. `None` cache directory (no `$HOME`) is a config error.
pub fn sync(chain: &impl Chain, cfg: &Config, full: bool) -> Result<Index, SdkError> {
    let path = cache_path(cfg, env::var("XDG_CACHE_HOME").ok(), env::var("HOME").ok())
        .ok_or_else(|| SdkError::Config("no cache directory: set XDG_CACHE_HOME or HOME".into()))?;
    sync_at(chain, cfg, full, &path)
}

pub fn cache_path(cfg: &Config, xdg: Option<String>, home: Option<String>) -> Option<PathBuf> {
    let base = match xdg.filter(|s| !s.is_empty()) {
        Some(x) => PathBuf::from(x),
        None => PathBuf::from(home.filter(|s| !s.is_empty())?).join(".cache"),
    };
    Some(
        base.join("lez-registry")
            .join(format!("{}.json", hex::encode(cfg.registry_id))),
    )
}

pub fn sync_at(
    chain: &impl Chain,
    cfg: &Config,
    full: bool,
    path: &Path,
) -> Result<Index, SdkError> {
    let reg = AccountId(cfg.registry_id);
    let root = match chain.get_actor_state(root_addr(&reg).0, cfg.registry_id)? {
        None => return finish(Index::default(), path),
        Some(b) => match decode_record(&b)? {
            State::Root(r) => r,
            _ => {
                return Err(SdkError::Decode(
                    "root account holds an unexpected record".into(),
                ));
            }
        },
    };
    let mut index = if full { Index::default() } else { load(path) };
    if !full && !still_valid(chain, cfg, &index, &root.head, root.count)? {
        index = Index::default();
    }
    // Entries are numbered 0..count, so the new ones are known without reading to a cached seq.
    let have = index.entries.keys().next_back().map_or(0, |s| s + 1);
    let mut ptr = root.head;
    // ponytail: sequential walk, one RPC per entry; upgrade to JSON-RPC batching or indexer events when sync gets slow
    for seq in (have..root.count).rev() {
        let a = ptr.ok_or_else(|| SdkError::Decode(format!("list ends before seq {seq}")))?;
        let entry = read_entry(chain, cfg, a.0)?;
        if entry.seq != seq {
            return Err(SdkError::Decode(format!(
                "entry at pointer has seq {}, expected {seq}",
                entry.seq
            )));
        }
        ptr = entry.prev_global;
        let header = read_header(chain, entry.program.0)?;
        index.entries.insert(
            seq,
            Indexed {
                entry,
                addr: a.0,
                has_program: header.is_some(),
                live_image_id: header.map(|h| h.image_id),
            },
        );
    }
    // The oldest new entry must link to the newest cached one, or the chain was rebuilt under us.
    if let Some(prev) = index
        .entries
        .get(&have.wrapping_sub(1))
        .filter(|_| have > 0)
        && have < root.count
        && ptr.map(|a| a.0) != Some(prev.addr)
    {
        return sync_at(chain, cfg, true, path);
    }
    finish(index, path)
}

/// Read the chosen rows from the chain again, so a row the caller is about to show is current
/// (a changed entry, or a program whose loader header moved). Nothing is replaced and nothing is
/// written unless every read works. `synced_at` stays: this is not a sync. A `seq` not in the
/// index is skipped.
// ponytail: one RPC after another, 2 per row; batch or check visible rows only when a user holds hundreds of records
pub fn recheck_at(
    chain: &impl Chain,
    cfg: &Config,
    index: &mut Index,
    seqs: &[u64],
    path: &Path,
) -> Result<(), SdkError> {
    let mut fresh = Vec::new();
    for &seq in seqs {
        let Some(old) = index.entries.get(&seq) else {
            continue;
        };
        let entry = read_entry(chain, cfg, old.addr)?;
        if entry.seq != seq {
            return Err(SdkError::Decode(format!(
                "entry at pointer has seq {}, expected {seq}",
                entry.seq
            )));
        }
        let header = read_header(chain, entry.program.0)?;
        fresh.push((
            seq,
            Indexed {
                entry,
                addr: old.addr,
                has_program: header.is_some(),
                live_image_id: header.map(|h| h.image_id),
            },
        ));
    }
    let mut next = index.clone();
    next.entries.extend(fresh);
    save(&next, path).map_err(|e| SdkError::Storage(format!("{}: {e}", path.display())))?;
    *index = next;
    Ok(())
}

/// ADR-21: false when the cache cannot belong to the live chain. `Root.count` not above the
/// highest cached `seq` means a reset (or a shorter list); with nothing new, the newest cached
/// entry must still be at its address.
fn still_valid(
    chain: &impl Chain,
    cfg: &Config,
    index: &Index,
    head: &Option<AccountId>,
    count: u64,
) -> Result<bool, SdkError> {
    let Some((&top, newest)) = index.entries.iter().next_back() else {
        return Ok(true);
    };
    if count <= top {
        return Ok(false);
    }
    if count == top + 1 {
        if head.map(|a| a.0) != Some(newest.addr) {
            return Ok(false);
        }
        return Ok(read_entry(chain, cfg, newest.addr).is_ok_and(|e| e.seq == top));
    }
    Ok(true)
}

pub(crate) fn read_entry(chain: &impl Chain, cfg: &Config, addr: Id) -> Result<Entry, SdkError> {
    let b = chain
        .get_actor_state(addr, cfg.registry_id)?
        .ok_or_else(|| SdkError::Decode("list pointer leads to an empty account".into()))?;
    match decode_record(&b)? {
        State::Account(a) => a
            .canonical
            .ok_or_else(|| SdkError::Decode("list pointer leads to a slot with no entry".into())),
        State::ThirdParty(e) => Ok(e),
        State::Root(_) => Err(SdkError::Decode("list pointer leads to the root".into())),
    }
}

fn finish(mut index: Index, path: &Path) -> Result<Index, SdkError> {
    index.synced_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    save(&index, path).map_err(|e| SdkError::Storage(format!("{}: {e}", path.display())))?;
    Ok(index)
}

#[derive(Serialize, Deserialize)]
struct File {
    synced_at: u64,
    entries: BTreeMap<u64, Row>,
}

/// Hex of the borsh bytes: `Entry` has no serde impls and the chain format is the one we own.
#[derive(Serialize, Deserialize)]
struct Row {
    addr: String,
    entry: String,
    has_program: bool,
    live_image_id: Option<String>,
}

fn save(index: &Index, path: &Path) -> std::io::Result<()> {
    let f = File {
        synced_at: index.synced_at,
        entries: index
            .entries
            .iter()
            .map(|(s, i)| {
                let row = Row {
                    addr: hex::encode(i.addr),
                    entry: hex::encode(
                        borsh::to_vec(&i.entry).expect("Borsh to a Vec cannot fail"),
                    ),
                    has_program: i.has_program,
                    live_image_id: i.live_image_id.map(hex::encode),
                };
                (*s, row)
            })
            .collect(),
    };
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_vec(&f).expect("plain data serialises"))?;
    fs::rename(tmp, path)
}

/// Missing file: empty. Unreadable or corrupt file: deleted, empty (so the caller does a full sync).
pub(crate) fn load(path: &Path) -> Index {
    let Ok(bytes) = fs::read(path) else {
        return Index::default();
    };
    parse(&bytes).unwrap_or_else(|| {
        let _ = fs::remove_file(path);
        Index::default()
    })
}

fn parse(bytes: &[u8]) -> Option<Index> {
    use borsh::BorshDeserialize;
    let f: File = serde_json::from_slice(bytes).ok()?;
    let id = |s: &str| -> Option<[u8; 32]> { hex::decode(s).ok()?.try_into().ok() };
    let mut entries = BTreeMap::new();
    for (seq, r) in f.entries {
        let entry = Entry::try_from_slice(&hex::decode(&r.entry).ok()?).ok()?;
        // a row of an older layout may still parse by chance: refuse it, the caller rebuilds
        if entry.seq != seq || entry.layout != LAYOUT {
            return None;
        }
        let live_image_id = match &r.live_image_id {
            Some(s) => Some(id(s)?),
            None => None,
        };
        entries.insert(
            seq,
            Indexed {
                entry,
                addr: id(&r.addr)?,
                has_program: r.has_program,
                live_image_id,
            },
        );
    }
    Some(Index {
        synced_at: f.synced_at,
        entries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::{ChainError, MemChain, TxHash, TxStatus};
    use crate::loader::{Header, LOADER_ID, encode_header};
    use registry_core::{AccountRecord, BuildConfig, Kind, LAYOUT, Root, encode_record};
    use sequencer_service_protocol::LeeTransaction;
    use std::cell::Cell;
    use std::time::Duration;

    const REG: Id = [9; 32];

    fn cfg() -> Config {
        Config {
            registry_id: REG,
            ..Config::default()
        }
    }

    /// MemChain that counts reads by kind: (root, registry entries, loader headers).
    #[derive(Default)]
    struct Counting {
        inner: MemChain,
        root: Cell<u32>,
        entries: Cell<u32>,
        headers: Cell<u32>,
        /// Reads of this address fail.
        down: Cell<Option<Id>>,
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
            if self.down.get() == Some(a) {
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

    fn prog(seq: u64) -> Id {
        [100 + seq as u8; 32]
    }

    fn entry(seq: u64, prev: Option<u64>) -> Entry {
        Entry {
            layout: LAYOUT,
            kind: Kind::Deployer,
            program: AccountId(prog(seq)),
            image_id: [seq as u8; 32],
            author: AccountId([6; 32]),
            name: format!("p{seq}"),
            version: "1.0.0".into(),
            author_label: "a".into(),
            description: "d".into(),
            tags: vec!["t".into()],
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
            seq,
            prev_global: prev.map(|p| AccountId(prog(p))),
            prev_by_author: None,
            prev_third_party: None,
        }
    }

    /// Chain with entries 0..n in the global list; programs with an even seq have a loader header.
    fn plant(c: &MemChain, from: u64, n: u64) {
        for s in from..n {
            let acct = AccountRecord {
                layout: LAYOUT,
                canonical: Some(entry(s, s.checked_sub(1))),
                tp_head: None,
                tp_count: 0,
                author_head: None,
                author_count: 0,
            };
            c.set_state(prog(s), REG, encode_record(&State::Account(acct)));
            if s % 2 == 0 {
                c.set_state(
                    prog(s),
                    LOADER_ID,
                    encode_header(&Header {
                        image_id: [s as u8 + 50; 32],
                        first_segment: [1; 32],
                        immutable: false,
                    }),
                );
            }
        }
        let root = Root {
            layout: LAYOUT,
            head: n.checked_sub(1).map(|s| AccountId(prog(s))),
            count: n,
        };
        c.set_state(
            root_addr(&AccountId(REG)).0,
            REG,
            encode_record(&State::Root(root)),
        );
    }

    #[test]
    fn incremental_sync_reads_only_new_entries() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("c/idx.json");
        let c = Counting::default();
        plant(&c.inner, 0, 5);
        let i = sync_at(&c, &cfg(), false, &path).unwrap();
        assert_eq!(c.reset(), (1, 5, 5));
        assert_eq!(
            i.entries.keys().copied().collect::<Vec<_>>(),
            vec![0, 1, 2, 3, 4]
        );
        // ADR-20: facts as of the sync
        assert_eq!(
            (i.entries[&0].has_program, i.entries[&0].live_image_id),
            (true, Some([50; 32]))
        );
        assert_eq!(
            (i.entries[&1].has_program, i.entries[&1].live_image_id),
            (false, None)
        );

        plant(&c.inner, 5, 7);
        let j = sync_at(&c, &cfg(), false, &path).unwrap();
        assert_eq!(c.reset(), (1, 2, 2));
        assert_eq!(j.entries.len(), 7);
        assert_eq!(j.entries[&6].entry.name, "p6");

        // nothing new: Root plus one entry read to confirm the newest cached one is still there
        sync_at(&c, &cfg(), false, &path).unwrap();
        assert_eq!(c.reset(), (1, 1, 0));
        // the file round-trips
        assert_eq!(load(&path).entries, j.entries);
        // full re-reads everything
        sync_at(&c, &cfg(), true, &path).unwrap();
        assert_eq!(c.reset(), (1, 7, 7));
    }

    #[test]
    fn chain_reset_rebuilds_the_index() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("idx.json");
        let c = Counting::default();
        plant(&c.inner, 0, 5);
        sync_at(&c, &cfg(), false, &path).unwrap();
        // restarted network: one entry again, with other contents
        let fresh = Counting::default();
        plant(&fresh.inner, 0, 1);
        fresh.inner.set_state(
            prog(0),
            REG,
            encode_record(&State::Account(AccountRecord {
                layout: LAYOUT,
                canonical: Some(Entry {
                    name: "new".into(),
                    ..entry(0, None)
                }),
                tp_head: None,
                tp_count: 0,
                author_head: None,
                author_count: 0,
            })),
        );
        let i = sync_at(&fresh, &cfg(), false, &path).unwrap();
        assert_eq!(i.entries.len(), 1);
        assert_eq!(i.entries[&0].entry.name, "new");
    }

    #[test]
    fn longer_chain_with_broken_link_is_an_error() {
        // cache holds 0..3; the live chain has 5 entries whose seq 2 lies elsewhere
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("idx.json");
        let c = Counting::default();
        plant(&c.inner, 0, 3);
        sync_at(&c, &cfg(), false, &path).unwrap();
        let other = Counting::default();
        plant(&other.inner, 0, 5);
        // seq 3 now points at a different predecessor than the cached seq 2
        let mut e3 = entry(3, Some(9));
        e3.prev_global = Some(AccountId([77; 32]));
        other.inner.set_state(
            prog(3),
            REG,
            encode_record(&State::Account(AccountRecord {
                layout: LAYOUT,
                canonical: Some(e3),
                tp_head: None,
                tp_count: 0,
                author_head: None,
                author_count: 0,
            })),
        );
        // the broken link cannot be followed in a full walk either: surfaced as an error, not a bad index
        assert!(sync_at(&other, &cfg(), false, &path).is_err());
    }

    #[test]
    fn corrupt_cache_is_deleted_and_rebuilt() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("idx.json");
        fs::write(&path, b"{ not json").unwrap();
        let c = Counting::default();
        plant(&c.inner, 0, 3);
        let i = sync_at(&c, &cfg(), false, &path).unwrap();
        assert_eq!((i.entries.len(), c.reset()), (3, (1, 3, 3)));
        assert_eq!(load(&path).entries.len(), 3);
        fs::write(&path, b"garbage").unwrap();
        assert!(load(&path).entries.is_empty() && !path.exists());
    }

    #[test]
    fn layout_1_row_makes_the_index_rebuild() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("idx.json");
        let c = Counting::default();
        plant(&c.inner, 0, 2);
        sync_at(&c, &cfg(), false, &path).unwrap();
        // a layout 1 row: the same entry without the listing pair, layout byte 1
        let mut f: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        let row = &mut f["entries"]["0"]["entry"];
        let mut b = hex::decode(row.as_str().unwrap()).unwrap();
        let tail = 8 + 8 + 4 + 8 + 1 + 1 + 1; // times, revision, seq, three None pointers
        let at = b.len() - tail - 36;
        assert_eq!(&b[at..at + 36], &[0; 36]);
        b.drain(at..at + 36);
        b[0] = 1;
        *row = hex::encode(b).into();
        fs::write(&path, serde_json::to_vec(&f).unwrap()).unwrap();
        assert!(load(&path).entries.is_empty() && !path.exists());
        c.reset();
        let i = sync_at(&c, &cfg(), false, &path).unwrap();
        assert_eq!((i.entries.len(), c.reset().1), (2, 2));
    }

    #[test]
    fn empty_registry_and_cache_path() {
        let d = tempfile::tempdir().unwrap();
        let c = MemChain::default();
        assert!(
            sync_at(&c, &cfg(), false, &d.path().join("i.json"))
                .unwrap()
                .entries
                .is_empty()
        );
        let s = |x: &str| Some(x.to_string());
        let want = format!("/x/lez-registry/{}.json", "09".repeat(32));
        assert_eq!(
            cache_path(&cfg(), s("/x"), s("/h")).unwrap(),
            PathBuf::from(&want)
        );
        assert!(
            cache_path(&cfg(), None, s("/h"))
                .unwrap()
                .starts_with("/h/.cache/lez-registry")
        );
        assert!(cache_path(&cfg(), None, None).is_none());
    }

    fn synced(c: &Counting, n: u64) -> (tempfile::TempDir, PathBuf, Index) {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("idx.json");
        plant(&c.inner, 0, n);
        let i = sync_at(c, &cfg(), false, &path).unwrap();
        c.reset();
        (d, path, i)
    }

    fn set_entry(c: &MemChain, e: Entry) {
        let seq = e.seq;
        c.set_state(
            prog(seq),
            REG,
            encode_record(&State::Account(AccountRecord {
                layout: LAYOUT,
                canonical: Some(e),
                tp_head: None,
                tp_count: 0,
                author_head: None,
                author_count: 0,
            })),
        );
    }

    #[test]
    fn recheck_reads_two_rows_not_the_root() {
        let c = Counting::default();
        let (_d, path, mut i) = synced(&c, 5);
        let at = i.synced_at;
        recheck_at(&c, &cfg(), &mut i, &[1, 3], &path).unwrap();
        assert_eq!(c.reset(), (0, 2, 2));
        assert_eq!((i.synced_at, i.entries.len()), (at, 5));
        assert_eq!(load(&path).synced_at, at);
    }

    #[test]
    fn recheck_picks_up_an_updated_entry_and_a_moved_header() {
        let c = Counting::default();
        let (_d, path, mut i) = synced(&c, 5);
        let mut e = entry(1, Some(0));
        e.version = "2.0.0".into();
        e.image_id = [77; 32];
        e.revision = 1;
        set_entry(&c.inner, e.clone());
        c.inner.set_state(
            prog(2),
            LOADER_ID,
            encode_header(&Header {
                image_id: [88; 32],
                first_segment: [1; 32],
                immutable: false,
            }),
        );
        recheck_at(&c, &cfg(), &mut i, &[1, 2], &path).unwrap();
        assert_eq!(i.entries[&1].entry, e);
        assert_eq!(i.entries[&2].live_image_id, Some([88; 32]));
        assert_eq!(i.entries[&0].live_image_id, Some([50; 32]));
        let on_disk = load(&path);
        assert_eq!(on_disk.entries, i.entries);
        assert_eq!(on_disk.entries[&1].entry.version, "2.0.0");
    }

    #[test]
    fn recheck_error_changes_neither_memory_nor_file() {
        let c = Counting::default();
        let (_d, path, mut i) = synced(&c, 5);
        let before = i.clone();
        let bytes = fs::read(&path).unwrap();
        let mut e = entry(1, Some(0));
        e.version = "2.0.0".into();
        set_entry(&c.inner, e);
        c.down.set(Some(prog(3)));
        assert!(recheck_at(&c, &cfg(), &mut i, &[1, 3], &path).is_err());
        assert_eq!(i, before);
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}
