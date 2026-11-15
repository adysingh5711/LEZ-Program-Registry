//! Logos Storage access (ADR-15). `storage_module` has no HTTP API, so `CtlBlobs`
//! drives the user's node with `logosctl call storage_module <method> <args>`.
//! The CID is text and only a locator: callers check the SHA-256.

use crate::config::Config;
use crate::error::SdkError;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{fs, io};

/// Chunk size and advertise are constants so equal bytes give an equal CID.
pub const CHUNK: u32 = 65536;
const ADVERTISE: &str = "true";
const POLL: Duration = Duration::from_millis(150);
const PUT_WAIT: Duration = Duration::from_secs(30);

pub type Cid = String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlobError {
    /// No `logosctl` to run.
    NotConfigured,
    /// Daemon or node down, content missing, over the cap, or out of time.
    Unresolvable(String),
}

impl std::fmt::Display for BlobError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotConfigured => f.write_str("logosctl not found: set storage_ctl or LOGOSCTL"),
            Self::Unresolvable(r) => f.write_str(r),
        }
    }
}
impl std::error::Error for BlobError {}
impl From<BlobError> for SdkError {
    fn from(e: BlobError) -> Self {
        Self::Storage(e.to_string())
    }
}

pub trait Blobs {
    fn put(&self, bytes: &[u8]) -> Result<Cid, BlobError>;
    /// Refuses content over `max_bytes`; gives up after `timeout`.
    fn get(&self, cid: &str, max_bytes: usize, timeout: Duration) -> Result<Vec<u8>, BlobError>;
    /// Fetch into the user's own node with advertising on, so it keeps serving the content.
    fn pin(&self, cid: &str) -> Result<(), BlobError>;
}

/// In-memory store for unit tests. Its CIDs are not real CIDs.
#[derive(Default)]
pub struct MemBlobs(Mutex<HashMap<Cid, Vec<u8>>>);

impl Blobs for MemBlobs {
    fn put(&self, bytes: &[u8]) -> Result<Cid, BlobError> {
        let cid = format!("mem{}", hex::encode(Sha256::digest(bytes)));
        self.0.lock().unwrap().insert(cid.clone(), bytes.to_vec());
        Ok(cid)
    }
    fn get(&self, cid: &str, max_bytes: usize, _: Duration) -> Result<Vec<u8>, BlobError> {
        let b = self
            .0
            .lock()
            .unwrap()
            .get(cid)
            .cloned()
            .ok_or_else(|| BlobError::Unresolvable("not found".into()))?;
        if b.len() > max_bytes {
            return Err(BlobError::Unresolvable(format!(
                "content is {} bytes, cap is {max_bytes}",
                b.len()
            )));
        }
        Ok(b)
    }
    fn pin(&self, cid: &str) -> Result<(), BlobError> {
        self.0
            .lock()
            .unwrap()
            .contains_key(cid)
            .then_some(())
            .ok_or_else(|| BlobError::Unresolvable("not found".into()))
    }
}

pub struct CtlBlobs {
    bin: String,
    dir: Option<String>,
}

impl CtlBlobs {
    pub fn new(c: &Config) -> Self {
        Self {
            bin: c.storage_ctl_bin(),
            dir: c.storage_ctl_dir.clone(),
        }
    }

    /// One `logosctl call`; returns the module's `result.value`.
    // ponytail: no per-call timeout; a hung daemon blocks that call. Add a kill-after wait if it shows up.
    fn call(&self, method: &str, args: &[&str]) -> Result<Value, BlobError> {
        let r = self.call_raw(method, args)?;
        if r["success"] != true {
            return Err(BlobError::Unresolvable(format!(
                "storage {method}: {}",
                r["error"].as_str().unwrap_or("failed")
            )));
        }
        Ok(r["value"].clone())
    }

    /// One `logosctl call`; returns the reply's `result` as is (a few methods, like `isRunning`, return a bare value).
    fn call_raw(&self, method: &str, args: &[&str]) -> Result<Value, BlobError> {
        let mut cmd = Command::new(&self.bin);
        cmd.args(["call", "storage_module", method]).args(args);
        if let Some(d) = &self.dir {
            cmd.env("LOGOSCTL_CONFIG_DIR", d);
        }
        let out = cmd.output().map_err(|e| match e.kind() {
            io::ErrorKind::NotFound => BlobError::NotConfigured,
            _ => BlobError::Unresolvable(format!("cannot run {}: {e}", self.bin)),
        })?;
        let down = |m: String| BlobError::Unresolvable(format!("storage {method}: {m}"));
        let v: Value = serde_json::from_slice(&out.stdout).map_err(|_| {
            down(format!(
                "no JSON reply (exit {:?}): {}",
                out.status.code(),
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        })?;
        if v["status"] != "ok" {
            return Err(down(
                v["message"]
                    .as_str()
                    .unwrap_or("daemon not reachable")
                    .into(),
            ));
        }
        Ok(v["result"].clone())
    }

    /// `Ok(true)` when the daemon answers and its node runs (`isRunning`).
    pub fn node_running(&self) -> Result<bool, BlobError> {
        Ok(self.call_raw("isRunning", &[])? == true)
    }

    fn manifest(&self, pred: impl Fn(&Value) -> bool) -> Result<Option<Value>, BlobError> {
        Ok(self
            .call("manifests", &[])?
            .as_array()
            .and_then(|a| a.iter().find(|m| pred(m)).cloned()))
    }

    fn exists(&self, cid: &str) -> Result<bool, BlobError> {
        Ok(self.call("exists", &[cid])? == true)
    }
}

/// A fresh name per call: under the OS temp dir, unique by pid, clock and counter.
fn tmp_name(tag: &str) -> String {
    static N: AtomicU32 = AtomicU32::new(0);
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!(
        "lezreg-{tag}-{}-{t}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    )
}

struct TmpFile(PathBuf);
impl Drop for TmpFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0).or_else(|_| fs::remove_dir(&self.0));
    }
}

impl Blobs for CtlBlobs {
    // `uploadFinalize` gives no CID through logosctl, so use the spike's path: `uploadUrl` on a
    // temp file, then find its manifest by filename. The filename is part of the CID, so it is the
    // content hash: equal bytes give an equal CID. Temp dir per call keeps concurrent puts apart.
    fn put(&self, bytes: &[u8]) -> Result<Cid, BlobError> {
        let name = hex::encode(sha(bytes));
        let dir = TmpFile(std::env::temp_dir().join(tmp_name("up")));
        fs::create_dir(&dir.0).map_err(|e| BlobError::Unresolvable(format!("temp dir: {e}")))?;
        let f = TmpFile(dir.0.join(&name));
        fs::write(&f.0, bytes).map_err(|e| BlobError::Unresolvable(format!("temp file: {e}")))?;
        self.call(
            "uploadUrl",
            &[path_str(&f.0), &CHUNK.to_string(), ADVERTISE],
        )?;
        let end = Instant::now() + PUT_WAIT;
        loop {
            if let Some(m) = self.manifest(|m| m["filename"] == name.as_str())? {
                return m["cid"]
                    .as_str()
                    .map(Into::into)
                    .ok_or_else(|| BlobError::Unresolvable("manifest without cid".into()));
            }
            if Instant::now() >= end {
                return Err(BlobError::Unresolvable(
                    "upload produced no manifest in time".into(),
                ));
            }
            std::thread::sleep(POLL);
        }
    }

    // `downloadToUrl` returns before the file is complete: wait for its size to reach `datasetSize`.
    fn get(&self, cid: &str, max_bytes: usize, timeout: Duration) -> Result<Vec<u8>, BlobError> {
        let end = Instant::now() + timeout;
        let f = TmpFile(std::env::temp_dir().join(tmp_name("down")));
        self.call(
            "downloadToUrl",
            &[
                cid,
                path_str(&f.0),
                "false",
                &CHUNK.to_string(),
                "false",
                ADVERTISE,
            ],
        )?;
        loop {
            if let Some(m) = self.manifest(|m| m["cid"] == cid)? {
                let want = m["datasetSize"].as_u64().unwrap_or(0) as usize;
                if want > max_bytes {
                    return Err(BlobError::Unresolvable(format!(
                        "content is {want} bytes, cap is {max_bytes}"
                    )));
                }
                if fs::metadata(&f.0).is_ok_and(|md| md.len() as usize == want) {
                    return fs::read(&f.0)
                        .map_err(|e| BlobError::Unresolvable(format!("read download: {e}")));
                }
            }
            if Instant::now() >= end {
                return Err(BlobError::Unresolvable(format!(
                    "download of {cid} timed out"
                )));
            }
            std::thread::sleep(POLL);
        }
    }

    fn pin(&self, cid: &str) -> Result<(), BlobError> {
        self.call("fetch", &[cid, "false", ADVERTISE])?;
        if self.exists(cid)? {
            Ok(())
        } else {
            Err(BlobError::Unresolvable(format!(
                "{cid} is not on this node after fetch"
            )))
        }
    }
}

fn path_str(p: &Path) -> &str {
    p.to_str().expect("temp path is UTF-8")
}

/// Parse and re-serialise: keys sorted (default map), no whitespace.
pub fn canonical_json(bytes: &[u8]) -> Result<Vec<u8>, SdkError> {
    let v: Value =
        serde_json::from_slice(bytes).map_err(|e| SdkError::Decode(format!("not JSON: {e}")))?;
    serde_json::to_vec(&sort(v)).map_err(|e| SdkError::Decode(e.to_string()))
}

// Robust if another crate turns on serde_json's `preserve_order`.
fn sort(v: Value) -> Value {
    match v {
        Value::Object(m) => Value::Object(
            m.into_iter()
                .map(|(k, v)| (k, sort(v)))
                .collect::<std::collections::BTreeMap<_, _>>()
                .into_iter()
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.into_iter().map(sort).collect()),
        v => v,
    }
}

fn sha(b: &[u8]) -> [u8; 32] {
    Sha256::digest(b).into()
}

/// Upload the canonical form of an IDL. The SHA-256 is of the canonical bytes.
pub fn publish_idl(blobs: &dyn Blobs, bytes: &[u8]) -> Result<(Cid, [u8; 32]), SdkError> {
    let canon = canonical_json(bytes)?;
    Ok((blobs.put(&canon)?, sha(&canon)))
}

/// The on-chain `idl_sha256` for these IDL bytes: SHA-256 of the canonical form.
pub fn idl_sha256(bytes: &[u8]) -> Result<[u8; 32], SdkError> {
    Ok(sha(&canonical_json(bytes)?))
}

/// Upload a source archive as is.
pub fn upload_archive(blobs: &dyn Blobs, bytes: &[u8]) -> Result<(Cid, [u8; 32]), SdkError> {
    Ok((blobs.put(bytes)?, sha(bytes)))
}

/// Outcome of pinning one CID of an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pinned {
    /// "idl", "source", "listing", "icon" or "screenshot".
    pub what: &'static str,
    pub cid: Cid,
    /// `Ok(bytes)` when the node holds the content and its SHA-256 matches the entry; else the reason.
    pub result: Result<usize, String>,
}

/// Pin one blob and check the bytes read back (the IDL by its canonical hash, the rest raw).
/// The bytes come back so the listing can read the blobs its manifest names.
fn pin_one(
    blobs: &dyn Blobs,
    what: &'static str,
    cid: &str,
    want: [u8; 32],
    cap: usize,
) -> (Pinned, Option<Vec<u8>>) {
    let got = blobs
        .pin(cid)
        .and_then(|()| blobs.get(cid, cap, Duration::from_secs(60)))
        .map_err(|e| e.to_string())
        .and_then(|b| {
            let h = if what == "idl" {
                idl_sha256(&b).ok()
            } else {
                Some(sha(&b))
            };
            if h == Some(want) {
                Ok(b)
            } else {
                Err("content does not match the on-chain SHA-256".into())
            }
        });
    let result = got.as_ref().map(Vec::len).map_err(Clone::clone);
    let p = Pinned {
        what,
        cid: cid.into(),
        result,
    };
    (p, got.ok())
}

/// Pin the IDL, the source archive and the listing an entry names (Req 52): ask the node to keep
/// them, read the bytes back and check them against the on-chain SHA-256. The listing is the
/// manifest and the icon and screenshots it names, each checked against its own hash. An entry
/// with no CID reports nothing.
pub fn pin_entry(blobs: &dyn Blobs, e: &registry_core::Entry) -> Vec<Pinned> {
    use crate::listing::{ICON_MAX, ListingManifest, MANIFEST_MAX, SHOT_MAX};
    const CAP: usize = 256 << 20;
    let idl = (!e.idl_cid.is_empty()).then(|| ("idl", e.idl_cid.clone(), e.idl_sha256, CAP));
    let src = e
        .source_cid
        .clone()
        .zip(e.source_sha256)
        .map(|(c, h)| ("source", c, h, CAP));
    let mut out: Vec<Pinned> = idl
        .into_iter()
        .chain(src)
        .map(|(what, cid, want, cap)| pin_one(blobs, what, &cid, want, cap).0)
        .collect();
    if !e.listing_cid.is_empty() {
        let (p, bytes) = pin_one(
            blobs,
            "listing",
            &e.listing_cid,
            e.listing_sha256,
            MANIFEST_MAX,
        );
        out.push(p);
        // Only a manifest that matched its hash and parses names more blobs to pin.
        if let Some(m) = bytes.and_then(|b| ListingManifest::parse(&b).ok()) {
            let shots = m
                .screenshots
                .iter()
                .map(|s| ("screenshot", &s.cid, &s.sha256, SHOT_MAX));
            let icon = m.icon.iter().map(|i| ("icon", &i.cid, &i.sha256, ICON_MAX));
            for (what, cid, hex_sha, cap) in icon.chain(shots) {
                let want = hex::decode(hex_sha).ok().and_then(|h| h.try_into().ok());
                out.push(match want {
                    Some(w) => pin_one(blobs, what, cid, w, cap).0,
                    None => Pinned {
                        what,
                        cid: cid.clone(),
                        result: Err("pointer has no valid SHA-256".into()),
                    },
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_canonical_json_sorts_keys_and_strips_space() {
        let c = canonical_json(br#"{ "b": 1, "a": {"z": [1, 2], "y": null} }"#).unwrap();
        assert_eq!(c, br#"{"a":{"y":null,"z":[1,2]},"b":1}"#);
        assert!(matches!(canonical_json(b"nope"), Err(SdkError::Decode(_))));
    }

    #[test]
    fn storage_idl_sha256_ignores_formatting() {
        let h = idl_sha256(br#"{ "b": 1, "a": 2 }"#).unwrap();
        assert_eq!(h, idl_sha256(br#"{"a":2,"b":1}"#).unwrap());
        assert_eq!(
            h,
            publish_idl(&MemBlobs::default(), br#"{"b":1,"a":2}"#)
                .unwrap()
                .1
        );
    }

    #[test]
    fn storage_publish_idl_hashes_canonical_bytes() {
        let m = MemBlobs::default();
        let (cid, h) = publish_idl(&m, br#"{ "b": 1, "a": 2 }"#).unwrap();
        let back = m.get(&cid, 1024, Duration::from_secs(1)).unwrap();
        assert_eq!(back, br#"{"a":2,"b":1}"#);
        assert_eq!(h, sha(&back));
        // same content, other formatting: same CID and hash
        assert_eq!(publish_idl(&m, br#"{"a":2,"b":1}"#).unwrap(), (cid, h));
        assert!(publish_idl(&m, b"not json").is_err());
    }

    #[test]
    fn storage_upload_archive_keeps_bytes() {
        let m = MemBlobs::default();
        let (cid, h) = upload_archive(&m, b"\x00tar").unwrap();
        assert_eq!(h, sha(b"\x00tar"));
        assert_eq!(m.get(&cid, 4, Duration::from_secs(1)).unwrap(), b"\x00tar");
        assert!(matches!(
            m.get(&cid, 3, Duration::from_secs(1)),
            Err(BlobError::Unresolvable(_))
        ));
        assert!(m.pin(&cid).is_ok() && m.pin("zz").is_err());
    }

    #[test]
    fn storage_pin_entry_checks_each_cid_against_the_entry_hashes() {
        use registry_core::{AccountId, BuildConfig, Entry, Kind};
        let m = MemBlobs::default();
        let (idl_cid, idl_h) = publish_idl(&m, br#"{"b":1,"a":2}"#).unwrap();
        let (src_cid, src_h) = upload_archive(&m, b"tar-bytes").unwrap();
        let mut e = Entry {
            layout: 1,
            kind: Kind::Deployer,
            program: AccountId([1; 32]),
            image_id: [2; 32],
            author: AccountId([3; 32]),
            name: "n".into(),
            version: "1".into(),
            author_label: "a".into(),
            description: "d".into(),
            tags: vec![],
            idl_cid: idl_cid.clone(),
            idl_sha256: idl_h,
            listing_cid: String::new(),
            listing_sha256: [0; 32],
            source_url: String::new(),
            source_commit: "c".into(),
            source_cid: Some(src_cid.clone()),
            source_sha256: Some(src_h),
            build: BuildConfig {
                builder: "b".into(),
                manifest_path: "m".into(),
                bin: "x".into(),
                features: String::new(),
                locked: true,
            },
            registered_at_ms: 0,
            updated_at_ms: 0,
            revision: 0,
            seq: 0,
            prev_global: None,
            prev_by_author: None,
            prev_third_party: None,
        };
        let r = pin_entry(&m, &e);
        assert_eq!(
            r.iter()
                .map(|p| (p.what, p.result.clone()))
                .collect::<Vec<_>>(),
            [("idl", Ok(13)), ("source", Ok(9))]
        );
        // a wrong on-chain hash, a CID the node lacks, and an entry with nothing to pin
        e.source_sha256 = Some([0; 32]);
        e.idl_cid = "missing".into();
        let r = pin_entry(&m, &e);
        assert!(r.iter().all(|p| p.result.is_err()), "{r:?}");
        e.idl_cid.clear();
        e.source_cid = None;
        assert!(pin_entry(&m, &e).is_empty());
    }

    fn bare_entry() -> registry_core::Entry {
        use registry_core::{AccountId, BuildConfig, Entry, Kind};
        Entry {
            layout: registry_core::LAYOUT,
            kind: Kind::Deployer,
            program: AccountId([1; 32]),
            image_id: [2; 32],
            author: AccountId([3; 32]),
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
            registered_at_ms: 0,
            updated_at_ms: 0,
            revision: 0,
            seq: 0,
            prev_global: None,
            prev_by_author: None,
            prev_third_party: None,
        }
    }

    #[test]
    fn storage_pin_entry_pins_the_listing_and_the_blobs_it_names() {
        use crate::listing::{ListingManifest, Pointer, Screenshot};
        use sha2::Digest;
        let m = MemBlobs::default();
        let sha = |b: &[u8]| -> [u8; 32] { Sha256::digest(b).into() };
        let (icon, shot) = (m.put(b"icon").unwrap(), m.put(b"shot").unwrap());
        let man = ListingManifest {
            icon: Some(Pointer::new(&icon, &sha(b"icon"))),
            screenshots: vec![Screenshot {
                cid: shot,
                sha256: hex::encode([0u8; 32]), // wrong on purpose
                mime: "image/png".into(),
                caption: None,
            }],
            ..Default::default()
        }
        .to_canonical()
        .unwrap();
        let mut e = bare_entry();
        e.listing_cid = m.put(&man).unwrap();
        e.listing_sha256 = sha(&man);
        let r = pin_entry(&m, &e);
        let got: Vec<_> = r.iter().map(|p| (p.what, p.result.is_ok())).collect();
        assert_eq!(
            got,
            [("listing", true), ("icon", true), ("screenshot", false)]
        );
        // a manifest that fails its hash names nothing more to pin
        e.listing_sha256 = [1; 32];
        assert_eq!(pin_entry(&m, &e).len(), 1);
    }

    #[test]
    fn storage_ctl_missing_binary_is_not_configured() {
        let c = CtlBlobs {
            bin: "/nonexistent/logosctl".into(),
            dir: None,
        };
        assert_eq!(c.put(b"x"), Err(BlobError::NotConfigured));
        assert_eq!(c.pin("z"), Err(BlobError::NotConfigured));
    }

    #[test]
    fn storage_ctl_no_daemon_is_unresolvable() {
        // `false` runs and exits 1 with no output: same shape as a dead daemon.
        let c = CtlBlobs {
            bin: "false".into(),
            dir: None,
        };
        assert!(matches!(
            c.get("z", 10, Duration::from_millis(200)),
            Err(BlobError::Unresolvable(_))
        ));
    }

    /// Needs a running local node: `scripts/storage-local.sh start`.
    #[test]
    #[ignore]
    fn storage_local_node_roundtrip() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut cfg = Config::local(root);
        cfg.storage_ctl.get_or_insert_with(|| {
            format!(
                "{}/Dev/Hackathons/logos-works/cairn-catalog-test/logoscore/bin/logosctl",
                std::env::var("HOME").unwrap_or_default()
            )
        });
        let b = CtlBlobs::new(&cfg);
        let nonce = tmp_name("t");
        let idl = format!(r#"{{ "version": "0.1", "nonce": "{nonce}", "instructions": [] }}"#);
        let (cid, h) = publish_idl(&b, idl.as_bytes()).unwrap();
        assert_eq!(cid.len(), 52, "{cid}");
        let back = b.get(&cid, 1 << 20, Duration::from_secs(20)).unwrap();
        assert_eq!(sha(&back), h);
        // equal bytes, equal CID
        assert_eq!(publish_idl(&b, idl.as_bytes()).unwrap().0, cid);
        b.pin(&cid).unwrap();
        // cap
        assert!(matches!(
            b.get(&cid, 4, Duration::from_secs(5)),
            Err(BlobError::Unresolvable(_))
        ));
        // archive larger than one chunk
        let big: Vec<u8> = (0..150_000u32)
            .map(|i| (i % 251) as u8)
            .chain(nonce.bytes())
            .collect();
        let (acid, ah) = upload_archive(&b, &big).unwrap();
        assert_eq!(
            sha(&b.get(&acid, 1 << 20, Duration::from_secs(20)).unwrap()),
            ah
        );
    }
}
