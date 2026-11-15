//! Search over the local index, and live walks of one author's or one program's entries.
//!
//! Order (ADR-20, facts only, not a score): entries whose program account holds a loader header
//! first, then deployer before third-party, then newest `seq` first.

use crate::chain::Chain;
use crate::config::{Config, Id};
use crate::error::SdkError;
use crate::index::{Index, read_entry};
use registry_core::{AccountId, Entry, Kind, State, decode_record};

#[derive(Debug, Clone, Default)]
pub struct Query {
    /// Case-insensitive substring of the entry name.
    pub name: Option<String>,
    /// Author account id (base58 or hex) or author label, exact.
    pub author: Option<String>,
    /// Exact tag.
    pub tag: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit<'a> {
    pub program: Id,
    pub kind: Kind,
    /// The program account held no loader header at sync time (ADR-20).
    pub no_program: bool,
    /// The loader header's image id when the row was last read.
    pub live_image_id: Option<[u8; 32]>,
    pub entry: &'a Entry,
}

/// Every index entry that matches all given fields, in ADR-20 order. An empty query lists all.
pub fn search<'a>(index: &'a Index, q: &Query) -> Vec<Hit<'a>> {
    let name = q.name.as_ref().map(|n| n.to_lowercase());
    let mut hits: Vec<Hit> = index
        .entries
        .values()
        .filter(|i| {
            let e = &i.entry;
            name.as_ref()
                .is_none_or(|n| e.name.to_lowercase().contains(n))
                && q.author.as_ref().is_none_or(|a| {
                    *a == e.author_label
                        || *a == bs58::encode(e.author.0).into_string()
                        || a.eq_ignore_ascii_case(&hex::encode(e.author.0))
                })
                && q.tag.as_ref().is_none_or(|t| e.tags.contains(t))
        })
        .map(|i| Hit {
            program: i.entry.program.0,
            kind: i.entry.kind,
            no_program: !i.has_program,
            live_image_id: i.live_image_id,
            entry: &i.entry,
        })
        .collect();
    hits.sort_by_key(|h| {
        (
            h.no_program,
            h.kind == Kind::ThirdParty,
            std::cmp::Reverse(h.entry.seq),
        )
    });
    hits
}

/// Live: entries written by `author`, newest first, from `(author, registry)`.
pub fn by_author(chain: &impl Chain, cfg: &Config, author: Id) -> Result<Vec<Entry>, SdkError> {
    let (head, count) = match account(chain, cfg, author)? {
        Some(a) => (a.author_head, a.author_count),
        None => return Ok(vec![]),
    };
    walk(chain, cfg, head, count, |e| e.prev_by_author)
}

/// Live: third-party entries about `program`, newest first, from `(program, registry)`.
pub fn third_party(chain: &impl Chain, cfg: &Config, program: Id) -> Result<Vec<Entry>, SdkError> {
    let (head, count) = match account(chain, cfg, program)? {
        Some(a) => (a.tp_head, a.tp_count),
        None => return Ok(vec![]),
    };
    walk(chain, cfg, head, count, |e| e.prev_third_party)
}

fn account(
    chain: &impl Chain,
    cfg: &Config,
    id: Id,
) -> Result<Option<registry_core::AccountRecord>, SdkError> {
    match chain.get_actor_state(id, cfg.registry_id)? {
        None => Ok(None),
        Some(b) => match decode_record(&b)? {
            State::Account(a) => Ok(Some(a)),
            _ => Err(SdkError::Decode(
                "registry account holds an unexpected record".into(),
            )),
        },
    }
}

/// Follow `next` from `head`. The recorded count bounds the walk, so a looped chain errors
/// instead of spinning.
fn walk(
    chain: &impl Chain,
    cfg: &Config,
    head: Option<AccountId>,
    count: u32,
    next: fn(&Entry) -> Option<AccountId>,
) -> Result<Vec<Entry>, SdkError> {
    let mut out = Vec::new();
    let mut ptr = head;
    while let Some(a) = ptr {
        if out.len() as u32 >= count {
            return Err(SdkError::Decode(
                "list is longer than its recorded count".into(),
            ));
        }
        let e = read_entry(chain, cfg, a.0)?;
        ptr = next(&e);
        out.push(e);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::MemChain;
    use crate::index::Indexed;
    use registry_core::{AccountRecord, BuildConfig, LAYOUT, encode_record};

    const REG: Id = [9; 32];
    const AUTH: Id = [6; 32];

    fn cfg() -> Config {
        Config {
            registry_id: REG,
            ..Config::default()
        }
    }

    fn entry(seq: u64, kind: Kind, name: &str) -> Entry {
        Entry {
            layout: LAYOUT,
            kind,
            program: AccountId([100 + seq as u8; 32]),
            image_id: [0; 32],
            author: AccountId(AUTH),
            name: name.into(),
            version: "1.0.0".into(),
            author_label: "Ada".into(),
            description: "d".into(),
            tags: vec!["defi".into()],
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
            prev_global: None,
            prev_by_author: None,
            prev_third_party: None,
        }
    }

    fn index(rows: &[(Entry, bool)]) -> Index {
        let entries = rows
            .iter()
            .map(|(e, has)| {
                (
                    e.seq,
                    Indexed {
                        entry: e.clone(),
                        addr: e.program.0,
                        has_program: *has,
                        live_image_id: None,
                    },
                )
            })
            .collect();
        Index {
            synced_at: 0,
            entries,
        }
    }

    fn seqs(h: &[Hit]) -> Vec<u64> {
        h.iter().map(|h| h.entry.seq).collect()
    }

    #[test]
    fn order_is_program_then_deployer_then_newest() {
        let ix = index(&[
            (entry(0, Kind::Deployer, "Swap"), true),
            (entry(1, Kind::Deployer, "swap-fake"), false), // deployer entry on a plain account
            (entry(2, Kind::ThirdParty, "Swapper"), true),
            (entry(3, Kind::Deployer, "Other"), true),
            (entry(4, Kind::Deployer, "swap2"), true),
        ]);
        let hits = search(
            &ix,
            &Query {
                name: Some("SWAP".into()),
                ..Query::default()
            },
        );
        // programs first (deployer 4, 0, then third-party 2), the plain-account deployer entry last
        assert_eq!(seqs(&hits), vec![4, 0, 2, 1]);
        assert!(hits[3].no_program && !hits[0].no_program);
        assert_eq!(
            (hits[2].kind, hits[0].program),
            (Kind::ThirdParty, [104; 32])
        );
        assert_eq!(seqs(&search(&ix, &Query::default())), vec![4, 3, 0, 2, 1]);
    }

    #[test]
    fn author_and_tag_filters() {
        let mut e = entry(1, Kind::Deployer, "b");
        e.author = AccountId([7; 32]);
        e.author_label = "Bob".into();
        e.tags = vec!["nft".into()];
        let ix = index(&[(entry(0, Kind::Deployer, "a"), true), (e, true)]);
        let q = |a: Option<&str>, t: Option<&str>| Query {
            name: None,
            author: a.map(Into::into),
            tag: t.map(Into::into),
        };
        assert_eq!(seqs(&search(&ix, &q(Some("Bob"), None))), vec![1]);
        assert_eq!(
            seqs(&search(
                &ix,
                &q(Some(&bs58::encode(AUTH).into_string()), None)
            )),
            vec![0]
        );
        assert_eq!(
            seqs(&search(&ix, &q(Some(&hex::encode([7u8; 32])), None))),
            vec![1]
        );
        assert_eq!(seqs(&search(&ix, &q(Some("bob"), None))), Vec::<u64>::new()); // label is exact
        assert_eq!(seqs(&search(&ix, &q(None, Some("nft")))), vec![1]);
        assert_eq!(
            seqs(&search(&ix, &q(Some("Ada"), Some("nft")))),
            Vec::<u64>::new()
        );
        assert_eq!(seqs(&search(&ix, &q(None, Some("nf")))), Vec::<u64>::new()); // tag is exact
    }

    fn put(c: &MemChain, addr: Id, state: State) {
        c.set_state(addr, REG, encode_record(&state));
    }
    fn acct() -> AccountRecord {
        AccountRecord {
            layout: LAYOUT,
            canonical: None,
            tp_head: None,
            tp_count: 0,
            author_head: None,
            author_count: 0,
        }
    }

    #[test]
    fn by_author_walks_prev_by_author() {
        let c = MemChain::default();
        assert!(by_author(&c, &cfg(), AUTH).unwrap().is_empty());
        // three entries by AUTH: seq 0 and 1 are deployer slots, seq 2 a third-party PDA
        let mut e0 = entry(0, Kind::Deployer, "a");
        let mut e1 = entry(1, Kind::Deployer, "b");
        let mut e2 = entry(2, Kind::ThirdParty, "c");
        e1.prev_by_author = Some(e0.program);
        e2.prev_by_author = Some(e1.program);
        e2.program = AccountId([50; 32]);
        let pda = [200; 32];
        for e in [&mut e0, &mut e1] {
            put(
                &c,
                e.program.0,
                State::Account(AccountRecord {
                    canonical: Some(e.clone()),
                    ..acct()
                }),
            );
        }
        put(&c, pda, State::ThirdParty(e2.clone()));
        put(
            &c,
            AUTH,
            State::Account(AccountRecord {
                author_head: Some(AccountId(pda)),
                author_count: 3,
                ..acct()
            }),
        );
        let got = by_author(&c, &cfg(), AUTH).unwrap();
        assert_eq!(got.iter().map(|e| e.seq).collect::<Vec<_>>(), vec![2, 1, 0]);

        // a loop is cut by the count
        e0.prev_by_author = Some(AccountId(pda));
        put(
            &c,
            e0.program.0,
            State::Account(AccountRecord {
                canonical: Some(e0),
                ..acct()
            }),
        );
        assert!(matches!(
            by_author(&c, &cfg(), AUTH),
            Err(SdkError::Decode(_))
        ));
    }

    #[test]
    fn third_party_walks_from_tp_head() {
        let c = MemChain::default();
        let p = [5; 32];
        assert!(third_party(&c, &cfg(), p).unwrap().is_empty());
        let (pda1, pda2) = ([201; 32], [202; 32]);
        let mut t1 = entry(1, Kind::ThirdParty, "t1");
        let mut t2 = entry(2, Kind::ThirdParty, "t2");
        t1.program = AccountId(p);
        t2.program = AccountId(p);
        t2.prev_third_party = Some(AccountId(pda1));
        put(&c, pda1, State::ThirdParty(t1));
        put(&c, pda2, State::ThirdParty(t2));
        put(
            &c,
            p,
            State::Account(AccountRecord {
                tp_head: Some(AccountId(pda2)),
                tp_count: 2,
                ..acct()
            }),
        );
        let got = third_party(&c, &cfg(), p).unwrap();
        assert_eq!(
            got.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(),
            vec!["t2", "t1"]
        );
    }
}
