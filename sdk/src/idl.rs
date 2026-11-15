//! `fetch_idl`: the IDL behind an entry, or the reason it is not there (architecture 8.4).
//! A failure here never fails a lookup. The bytes are checked against the on-chain SHA-256
//! before use, so a cached copy is as good as a fresh one (ADR-21): the blob cache is read
//! first and written only after the hash matches.

use crate::storage::{BlobError, Blobs, canonical_json};
use registry_core::Entry;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, fs};

pub const MAX_BYTES: usize = 1 << 20;
pub const MAX_DEPTH: usize = 64;
pub const TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdlStatus {
    Available(Value),
    /// No CID on the entry, or the node could not give the content.
    Unresolvable(String),
    /// The content is not what the entry's SHA-256 says.
    HashMismatch,
    /// Right hash, but not JSON, or nested deeper than `MAX_DEPTH`.
    ParseError(String),
    /// No storage client to ask, and nothing in the cache.
    NotConfigured,
}

/// `$XDG_CACHE_HOME/lez-registry/blobs`, else `$HOME/.cache/lez-registry/blobs` (pure, for tests).
pub fn blob_cache_dir(xdg: Option<String>, home: Option<String>) -> Option<PathBuf> {
    let base = match xdg.filter(|s| !s.is_empty()) {
        Some(x) => PathBuf::from(x),
        None => PathBuf::from(home.filter(|s| !s.is_empty())?).join(".cache"),
    };
    Some(base.join("lez-registry").join("blobs"))
}

pub fn fetch_idl(blobs: Option<&dyn Blobs>, entry: &Entry) -> IdlStatus {
    let dir = blob_cache_dir(env::var("XDG_CACHE_HOME").ok(), env::var("HOME").ok());
    fetch_idl_at(blobs, entry, dir.as_deref())
}

pub fn fetch_idl_at(blobs: Option<&dyn Blobs>, entry: &Entry, cache: Option<&Path>) -> IdlStatus {
    if entry.idl_cid.is_empty() {
        return IdlStatus::Unresolvable("the entry has no IDL".into());
    }
    let file = cache.map(|d| d.join(hex::encode(entry.idl_sha256)));
    // An unreadable, oversized or corrupt cache file is a miss, not an error.
    if let Some(Ok(b)) = file.as_ref().map(fs::read)
        && let Some(good) = verified(&b, &entry.idl_sha256)
    {
        return parse(&good);
    }
    let Some(blobs) = blobs else {
        return IdlStatus::NotConfigured;
    };
    let bytes = match blobs.get(&entry.idl_cid, MAX_BYTES, TIMEOUT) {
        Ok(b) if b.len() <= MAX_BYTES => b,
        Ok(b) => {
            return IdlStatus::Unresolvable(format!(
                "content is {} bytes, cap is {MAX_BYTES}",
                b.len()
            ));
        }
        Err(BlobError::NotConfigured) => return IdlStatus::NotConfigured,
        Err(BlobError::Unresolvable(r)) => return IdlStatus::Unresolvable(r),
    };
    let Some(good) = verified(&bytes, &entry.idl_sha256) else {
        return IdlStatus::HashMismatch;
    };
    if let Some(f) = &file {
        store(f, &good);
    }
    parse(&good)
}

/// The bytes to use if they are the IDL the entry names: as published, or in canonical form.
fn verified(bytes: &[u8], want: &[u8; 32]) -> Option<Vec<u8>> {
    if bytes.len() > MAX_BYTES {
        return None;
    }
    if sha(bytes) == *want {
        return Some(bytes.to_vec());
    }
    // Well-formed JSON only: canonicalising recurses, and the depth cap is checked first.
    if depth_ok(bytes) {
        let canon = canonical_json(bytes).ok()?;
        return (sha(&canon) == *want).then_some(canon);
    }
    None
}

fn parse(bytes: &[u8]) -> IdlStatus {
    if !depth_ok(bytes) {
        return IdlStatus::ParseError(format!("JSON nested deeper than {MAX_DEPTH}"));
    }
    match serde_json::from_slice(bytes) {
        Ok(v) => IdlStatus::Available(v),
        Err(e) => IdlStatus::ParseError(e.to_string()),
    }
}

/// Bracket depth by one pass over the bytes (no recursion), skipping strings.
/// It does not validate JSON; the parser does that once the depth is known to be safe.
fn depth_ok(bytes: &[u8]) -> bool {
    let (mut depth, mut in_str, mut esc) = (0usize, false, false);
    for &c in bytes {
        if in_str {
            match (esc, c) {
                (true, _) => esc = false,
                (false, b'\\') => esc = true,
                (false, b'"') => in_str = false,
                _ => {}
            }
            continue;
        }
        match c {
            b'"' => in_str = true,
            b'[' | b'{' => {
                depth += 1;
                if depth > MAX_DEPTH {
                    return false;
                }
            }
            b']' | b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    true
}

fn store(file: &Path, bytes: &[u8]) {
    // Best effort: the cache is an optimisation. Write then rename so a reader never sees half a file.
    let Some(dir) = file.parent() else { return };
    let tmp = file.with_extension(format!("tmp{}", std::process::id()));
    if fs::create_dir_all(dir).is_ok()
        && fs::write(&tmp, bytes).is_ok()
        && fs::rename(&tmp, file).is_err()
    {
        let _ = fs::remove_file(&tmp);
    }
}

fn sha(b: &[u8]) -> [u8; 32] {
    Sha256::digest(b).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{MemBlobs, publish_idl};
    use registry_core::{AccountId, BuildConfig, Kind, LAYOUT};
    use serde_json::json;

    fn entry(cid: &str, hash: [u8; 32]) -> Entry {
        Entry {
            layout: LAYOUT,
            kind: Kind::Deployer,
            program: AccountId([5; 32]),
            image_id: [2; 32],
            author: AccountId([6; 32]),
            name: "n".into(),
            version: "1".into(),
            author_label: "a".into(),
            description: "d".into(),
            tags: vec![],
            idl_cid: cid.into(),
            idl_sha256: hash,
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

    /// Put raw bytes, return an entry that names them correctly.
    fn stored(m: &MemBlobs, bytes: &[u8]) -> Entry {
        entry(&m.put(bytes).unwrap(), sha(bytes))
    }

    #[test]
    fn idl_available_and_cached_only_after_hash_matches() {
        let (m, d) = (MemBlobs::default(), tempfile::tempdir().unwrap());
        let (cid, h) = publish_idl(&m, br#"{ "b": 1, "a": [] }"#).unwrap();
        let e = entry(&cid, h);
        assert_eq!(
            fetch_idl_at(Some(&m), &e, Some(d.path())),
            IdlStatus::Available(json!({"a": [], "b": 1}))
        );
        assert!(d.path().join(hex::encode(h)).exists());
        // a wrong hash leaves no file
        let bad = entry(&cid, [7; 32]);
        assert_eq!(
            fetch_idl_at(Some(&m), &bad, Some(d.path())),
            IdlStatus::HashMismatch
        );
        assert!(!d.path().join(hex::encode([7u8; 32])).exists());
    }

    #[test]
    fn idl_cached_copy_needs_no_storage() {
        let (m, d) = (MemBlobs::default(), tempfile::tempdir().unwrap());
        let e = stored(&m, br#"{"a":1}"#);
        assert_eq!(
            fetch_idl_at(None, &e, Some(d.path())),
            IdlStatus::NotConfigured
        );
        fetch_idl_at(Some(&m), &e, Some(d.path()));
        assert_eq!(
            fetch_idl_at(None, &e, Some(d.path())),
            IdlStatus::Available(json!({"a": 1}))
        );
        // a corrupt cache file is a miss
        fs::write(d.path().join(hex::encode(e.idl_sha256)), b"junk").unwrap();
        assert_eq!(
            fetch_idl_at(None, &e, Some(d.path())),
            IdlStatus::NotConfigured
        );
        assert_eq!(
            fetch_idl_at(Some(&m), &e, Some(d.path())),
            IdlStatus::Available(json!({"a": 1}))
        );
    }

    #[test]
    fn idl_reformatted_content_matches_by_canonical_hash() {
        let m = MemBlobs::default();
        let canon = br#"{"a":1,"b":2}"#;
        let e = entry(&m.put(br#"{ "b": 2, "a": 1 }"#).unwrap(), sha(canon));
        assert_eq!(
            fetch_idl_at(Some(&m), &e, None),
            IdlStatus::Available(json!({"a": 1, "b": 2}))
        );
    }

    #[test]
    fn idl_missing_cid_and_no_cid() {
        let m = MemBlobs::default();
        assert!(matches!(
            fetch_idl_at(Some(&m), &entry("nope", [1; 32]), None),
            IdlStatus::Unresolvable(_)
        ));
        assert!(matches!(
            fetch_idl_at(Some(&m), &entry("", [1; 32]), None),
            IdlStatus::Unresolvable(_)
        ));
    }

    #[test]
    fn idl_invalid_json_with_right_hash_is_a_parse_error() {
        let m = MemBlobs::default();
        let e = stored(&m, b"not json");
        assert!(matches!(
            fetch_idl_at(Some(&m), &e, None),
            IdlStatus::ParseError(_)
        ));
    }

    #[test]
    fn idl_depth_cap_is_iterative_and_ignores_strings() {
        let m = MemBlobs::default();
        let nest = |n: usize| format!("{}{}", "[".repeat(n), "]".repeat(n));
        assert!(matches!(
            fetch_idl_at(Some(&m), &stored(&m, nest(MAX_DEPTH + 1).as_bytes()), None),
            IdlStatus::ParseError(_)
        ));
        assert!(matches!(
            fetch_idl_at(Some(&m), &stored(&m, nest(MAX_DEPTH).as_bytes()), None),
            IdlStatus::Available(_)
        ));
        // far past any parser stack: still just a status
        assert!(matches!(
            fetch_idl_at(Some(&m), &stored(&m, "[".repeat(200_000).as_bytes()), None),
            IdlStatus::ParseError(_)
        ));
        // brackets inside strings do not count
        let s = format!(r#"{{"k":"{}\"{}"}}"#, "[".repeat(100), "[".repeat(100));
        assert!(matches!(
            fetch_idl_at(Some(&m), &stored(&m, s.as_bytes()), None),
            IdlStatus::Available(_)
        ));
    }

    #[test]
    fn idl_too_large_is_unresolvable() {
        let m = MemBlobs::default();
        let big = format!(r#"["{}"]"#, "a".repeat(MAX_BYTES));
        assert!(matches!(
            fetch_idl_at(Some(&m), &stored(&m, big.as_bytes()), None),
            IdlStatus::Unresolvable(_)
        ));
    }

    #[test]
    fn idl_storage_not_configured() {
        struct NoCtl;
        impl Blobs for NoCtl {
            fn put(&self, _: &[u8]) -> Result<String, BlobError> {
                Err(BlobError::NotConfigured)
            }
            fn get(&self, _: &str, _: usize, _: Duration) -> Result<Vec<u8>, BlobError> {
                Err(BlobError::NotConfigured)
            }
            fn pin(&self, _: &str) -> Result<(), BlobError> {
                Err(BlobError::NotConfigured)
            }
        }
        assert_eq!(
            fetch_idl_at(Some(&NoCtl), &entry("c", [1; 32]), None),
            IdlStatus::NotConfigured
        );
        assert_eq!(
            fetch_idl_at(None, &entry("c", [1; 32]), None),
            IdlStatus::NotConfigured
        );
    }

    #[test]
    fn idl_cache_dir_prefers_xdg() {
        assert_eq!(
            blob_cache_dir(Some("/x".into()), Some("/h".into())),
            Some("/x/lez-registry/blobs".into())
        );
        assert_eq!(
            blob_cache_dir(None, Some("/h".into())),
            Some("/h/.cache/lez-registry/blobs".into())
        );
        assert_eq!(blob_cache_dir(Some(String::new()), None), None);
    }
}
