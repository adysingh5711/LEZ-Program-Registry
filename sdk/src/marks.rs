//! Local "verified" marks and the user's trusted publishers (ADR-08, ADR-19).
//!
//! `verified.json` sits next to `config.toml`: `{ registry_id_hex: { program_hex: Mark } }`.
//! A mark stores the claim hash it was written for. It counts only while the live entry hashes to
//! the same claim and the live loader header still shows the entry's image id, so an update that
//! swaps source or build, or a repointed header, silently retires it.

use crate::config::{Config, Id, config_path};
use crate::error::SdkError;
use registry_core::Entry;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{fs, io};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    pub image_id: String,
    pub commit: String,
    pub builder: String,
    pub at_ms: u64,
    /// Hex of [`claim`].
    pub claim: String,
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

/// Record that `entry` was rebuilt locally and matched. Replaces any earlier mark for the program.
pub fn set_mark_at(cfg: &Config, entry: &Entry, at_ms: u64, path: &Path) -> Result<Mark, SdkError> {
    let mut store = load(path)?;
    let mark = Mark {
        image_id: hex::encode(entry.image_id),
        commit: entry.source_commit.clone(),
        builder: entry.build.builder.clone(),
        at_ms,
        claim: hex::encode(claim(entry)),
    };
    store
        .entry(hex::encode(cfg.registry_id))
        .or_default()
        .insert(hex::encode(entry.program.0), mark.clone());
    let io = |e: io::Error| SdkError::Config(e.to_string());
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(io)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(&store).expect("plain map")).map_err(io)?;
    fs::rename(&tmp, path).map_err(io)?;
    Ok(mark)
}

/// The mark for `entry` under the config's registry, only while it still holds.
pub fn local_mark_at(
    cfg: &Config,
    entry: &Entry,
    live_image_id: [u8; 32],
    path: &Path,
) -> Result<Option<Mark>, SdkError> {
    if entry.image_id != live_image_id {
        return Ok(None);
    }
    let mark = load(path)?
        .get(&hex::encode(cfg.registry_id))
        .and_then(|m| m.get(&hex::encode(entry.program.0)))
        .cloned();
    Ok(mark.filter(|m| m.claim == hex::encode(claim(entry))))
}

fn default_path() -> Result<PathBuf, SdkError> {
    marks_path()
        .ok_or_else(|| SdkError::Config("no $HOME or $XDG_CONFIG_HOME for verified.json".into()))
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
}
