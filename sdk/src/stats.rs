//! Adoption counts from the local index (Req 30, 31, 32, 52): totals, distinct authors and image
//! ids, deployer versus third-party, entries per UTC month of `registered_at_ms`, and how many
//! carry a local verified mark. Team accounts can be dropped with an exclude list.

use crate::config::{Config, Id, parse_id};
use crate::index::{Index, Indexed};
use crate::marks::local_mark;
use registry_core::Kind;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stats {
    pub total: u64,
    pub authors: u64,
    pub image_ids: u64,
    pub deployer: u64,
    pub third_party: u64,
    /// "YYYY-MM" (UTC) to number of entries, oldest first.
    pub by_month: BTreeMap<String, u64>,
    /// Entries with a local mark that still holds.
    pub verified: u64,
}

/// Count `index` without entries by `exclude`d authors. `verified` says whether an entry has a mark.
pub fn stats(index: &Index, exclude: &[Id], verified: impl Fn(&Indexed) -> bool) -> Stats {
    let (mut authors, mut images) = (BTreeSet::new(), BTreeSet::new());
    let mut s = Stats::default();
    for i in index
        .entries
        .values()
        .filter(|i| !exclude.contains(&i.entry.author.0))
    {
        let e = &i.entry;
        s.total += 1;
        authors.insert(e.author.0);
        images.insert(e.image_id);
        match e.kind {
            Kind::Deployer => s.deployer += 1,
            Kind::ThirdParty => s.third_party += 1,
        }
        *s.by_month.entry(month(e.registered_at_ms)).or_default() += 1;
        s.verified += u64::from(verified(i));
    }
    (s.authors, s.image_ids) = (authors.len() as u64, images.len() as u64);
    s
}

/// `stats` with the real local marks of this machine.
pub fn stats_with_marks(index: &Index, cfg: &Config, exclude: &[Id]) -> Stats {
    stats(index, exclude, |i| {
        i.live_image_id
            .is_some_and(|live| local_mark(cfg, &i.entry, live).ok().flatten().is_some())
    })
}

/// One account id per line (base58); blank lines and `#` comments are skipped.
pub fn parse_exclude(text: &str) -> Result<Vec<Id>, String> {
    text.lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .filter(|l| !l.is_empty())
        .map(|l| parse_id(l).ok_or_else(|| format!("not a 32-byte account id: {l}")))
        .collect()
}

/// "YYYY-MM" of a Unix time in milliseconds, UTC (civil-from-days, proleptic Gregorian).
fn month(ms: u64) -> String {
    let z = (ms / 86_400_000) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}")
}

#[cfg(test)]
mod stats_tests {
    use super::*;
    use registry_core::{AccountId, BuildConfig, Entry};

    fn e(seq: u64, kind: Kind, author: u8, image: u8, at_ms: u64) -> Indexed {
        let entry = Entry {
            layout: 1,
            kind,
            program: AccountId([seq as u8; 32]),
            image_id: [image; 32],
            author: AccountId([author; 32]),
            name: "n".into(),
            version: "1".into(),
            author_label: "a".into(),
            description: "d".into(),
            tags: vec![],
            idl_cid: String::new(),
            idl_sha256: [0; 32],
            listing_cid: String::new(),
            listing_sha256: [0; 32],
            source_url: String::new(),
            source_commit: "c".into(),
            source_cid: None,
            source_sha256: None,
            build: BuildConfig {
                builder: "b".into(),
                manifest_path: "m".into(),
                bin: "x".into(),
                features: String::new(),
                locked: true,
            },
            registered_at_ms: at_ms,
            updated_at_ms: at_ms,
            revision: 0,
            seq,
            prev_global: None,
            prev_by_author: None,
            prev_third_party: None,
        };
        Indexed {
            entry,
            addr: [seq as u8; 32],
            has_program: true,
            live_image_id: Some([image; 32]),
        }
    }

    fn index(rows: Vec<Indexed>) -> Index {
        Index {
            synced_at: 1,
            entries: rows.into_iter().map(|i| (i.entry.seq, i)).collect(),
        }
    }

    #[test]
    fn stats_month_across_year_boundary_and_leap_day() {
        assert_eq!(month(0), "1970-01");
        assert_eq!(month(1_767_225_599_999), "2025-12"); // 2025-12-31T23:59:59.999Z
        assert_eq!(month(1_767_225_600_000), "2026-01"); // 2026-01-01T00:00:00Z
        assert_eq!(month(1_709_164_800_000), "2024-02"); // 2024-02-29
        assert_eq!(month(1_709_251_200_000), "2024-03");
        assert_eq!(month(951_782_400_000), "2000-02"); // 2000-02-29
    }

    #[test]
    fn stats_groups_by_month_across_a_year_boundary() {
        let idx = index(vec![
            e(0, Kind::Deployer, 1, 1, 1_767_225_599_999),
            e(1, Kind::Deployer, 2, 2, 1_767_225_600_000),
            e(2, Kind::Deployer, 3, 3, 1_769_000_000_000),
        ]);
        let s = stats(&idx, &[], |_| false);
        assert_eq!(
            s.by_month.into_iter().collect::<Vec<_>>(),
            [("2025-12".into(), 1), ("2026-01".into(), 2)]
        );
    }

    #[test]
    fn stats_distinct_counts_kinds_verified_and_exclude() {
        let idx = index(vec![
            e(0, Kind::Deployer, 1, 7, 0),
            e(1, Kind::ThirdParty, 1, 7, 0),
            e(2, Kind::Deployer, 2, 8, 0),
            e(3, Kind::Deployer, 9, 8, 0),
        ]);
        let s = stats(&idx, &[], |i| i.entry.seq < 2);
        assert_eq!(
            (
                s.total,
                s.authors,
                s.image_ids,
                s.deployer,
                s.third_party,
                s.verified
            ),
            (4, 3, 2, 3, 1, 2)
        );
        // dropping author 1 removes both of its entries and the image only it used
        let s = stats(&idx, &[[1; 32]], |_| true);
        assert_eq!(
            (
                s.total,
                s.authors,
                s.image_ids,
                s.deployer,
                s.third_party,
                s.verified
            ),
            (2, 2, 1, 2, 0, 2)
        );
        assert_eq!(stats(&Index::default(), &[], |_| true), Stats::default());
    }

    #[test]
    fn stats_exclude_file_skips_comments_and_rejects_junk() {
        let id = bs58::encode([4u8; 32]).into_string();
        let id2 = bs58::encode([5u8; 32]).into_string();
        assert_eq!(
            parse_exclude(&format!("# team\n{id}  # me\n\n{id2}\n")).unwrap(),
            vec![[4; 32], [5; 32]]
        );
        assert!(parse_exclude("nope").is_err());
    }
}
