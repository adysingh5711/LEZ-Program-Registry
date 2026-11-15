//! `ModuleBlobs`: the `Blobs` transport of the Core Module inside Basecamp (ADR-15). It calls
//! `storage_module` in process through the module host. The UI never talks to storage: it calls us.
//!
//! The wire is the one of `CtlBlobs` (same method names, chunk 65536, advertise on, a file named by
//! its SHA-256, and the same waits: poll `manifests` and the file size). It does NOT wait for the
//! `storageUploadDone` / `storageDownloadDone` events. A method of this module runs on the module
//! host's event-loop thread, and the host delivers a `storage_module` event on that same thread, so
//! an event cannot arrive while a method blocks waiting for it: `getIdl` timed out with the file
//! already on disk. A plain call is fine: the host spins a nested loop for its reply. The host calls
//! sit behind the small `Node` trait, so the logic runs in a unit test against a script. The real
//! `Live` node is built only outside tests: its `lp_*` symbols exist only in the plugin link.
//!
//! A node that is not running is started with the module's default config, once per `HOLD`.

use registry_sdk::storage::{BlobError, Blobs, Cid, CHUNK};
use serde_json::{json, Value};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// A plain call answers fast or not at all.
const CALL: Duration = Duration::from_secs(10);
/// `init`, `start` and the wait for `isRunning` on a cold node; also the wait for an upload's manifest.
const START: Duration = Duration::from_secs(60);
/// After a failed start: do not ask a dead Storage again at every call.
const HOLD: Duration = Duration::from_secs(30);
/// Between two polls of `manifests`.
const POLL: Duration = Duration::from_millis(100);

/// One call into `storage_module`.
pub trait Node: Send + Sync {
    /// The unwrapped `value` of a call (`{"success","value","error"}` is the shape of a `result` method).
    fn call(&self, method: &str, args: Value, limit: Duration) -> Result<Value, String>;
}

/// `{"success", "value", "error"}` is the answer of a `result` method. Anything else is the value.
pub fn value_of(v: Value) -> Result<Value, String> {
    match v.get("success") {
        Some(Value::Bool(false)) => Err(v["error"].as_str().unwrap_or("refused").to_string()),
        Some(_) => Ok(v.get("value").cloned().unwrap_or(Value::Null)),
        None => Ok(v),
    }
}

fn truthy(v: &Value) -> bool {
    matches!(v, Value::Bool(true)) || matches!(v.get("value"), Some(Value::Bool(true)))
}

fn down(e: String) -> BlobError {
    BlobError::Unresolvable(e)
}

pub struct ModuleBlobs<N: Node> {
    node: N,
    /// `Ok(())` once the node runs; after a failure the error and the time of the next try.
    state: Mutex<Result<(), (Instant, String)>>,
}

impl<N: Node> ModuleBlobs<N> {
    pub fn new(node: N) -> Self {
        // A first call checks `isRunning` at once: the expiry is already past.
        Self { node, state: Mutex::new(Err((Instant::now(), String::new()))) }
    }

    /// Make sure the node runs. `init` refuses a second call and the module is shared with
    /// `storage_ui`, so a refused `init` is not a failure: `start` and `isRunning` decide.
    // ponytail: runs inline on the first call (up to START) and holds the lock meanwhile. Move it to a thread if a UI call waits on it.
    fn ensure_running(&self) -> Result<(), BlobError> {
        let mut st = self.state.lock().unwrap();
        if let Err((until, why)) = &*st {
            if !why.is_empty() && Instant::now() < *until {
                return Err(down(why.clone()));
            }
            *st = self.bring_up().map_err(|e| (Instant::now() + HOLD, e));
        }
        st.clone().map_err(|(_, e)| down(e))
    }

    fn bring_up(&self) -> Result<(), String> {
        let n = &self.node;
        let running = |n: &N| n.call("isRunning", json!([]), CALL).map(|v| truthy(&v));
        if running(n)? {
            return Ok(());
        }
        let cfg = match n.call("loadConfigOrDefault", json!([]), CALL)? {
            Value::String(s) => s,
            v => v.to_string(),
        };
        let _ = n.call("init", json!([cfg]), START);
        if matches!(n.call("start", json!([]), START)?, Value::Bool(false)) {
            return Err("storage start was refused".into());
        }
        let end = Instant::now() + START;
        while !running(n)? {
            if Instant::now() > end {
                return Err("the Storage node did not start".into());
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        Ok(())
    }

    fn call(&self, method: &str, args: Value) -> Result<Value, BlobError> {
        self.node.call(method, args, CALL).map_err(|e| down(format!("storage {method}: {e}")))
    }

    /// Poll `manifests` until `f` gives an answer, or `Unresolvable("timeout")` after `limit`.
    fn poll<T>(&self, limit: Duration, f: impl Fn(&[Value]) -> Result<Option<T>, BlobError>) -> Result<T, BlobError> {
        let end = Instant::now() + limit;
        loop {
            let list = self.call("manifests", json!([]))?;
            if let Some(t) = f(list.as_array().map_or(&[], Vec::as_slice))? {
                return Ok(t);
            }
            if Instant::now() >= end {
                return Err(down("timeout".into()));
            }
            std::thread::sleep(POLL);
        }
    }
}

/// A scratch file under the OS temp dir, removed on drop. `name` is the file name inside a private dir.
struct Scratch(std::path::PathBuf);
impl Scratch {
    fn new(name: &str) -> Result<Self, BlobError> {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("lezreg-mod-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| down(format!("temp dir: {e}")))?;
        Ok(Self(dir.join(name)))
    }
    fn path(&self) -> &str {
        self.0.to_str().expect("temp path is UTF-8")
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
        if let Some(d) = self.0.parent() {
            let _ = std::fs::remove_dir(d);
        }
    }
}

impl<N: Node> Blobs for ModuleBlobs<N> {
    // The file name is part of the CID, so it is the content hash: equal bytes give an equal CID.
    fn put(&self, bytes: &[u8]) -> Result<Cid, BlobError> {
        use sha2::{Digest, Sha256};
        self.ensure_running()?;
        let name = hex::encode(Sha256::digest(bytes));
        let f = Scratch::new(&name)?;
        std::fs::write(&f.0, bytes).map_err(|e| down(format!("temp file: {e}")))?;
        self.call("uploadUrl", json!([f.path(), CHUNK, true]))?;
        self.poll(START, |ms| {
            Ok(ms.iter().find(|m| m["filename"] == name.as_str()).and_then(|m| m["cid"].as_str()).map(Into::into))
        })
    }

    // `downloadToUrl` returns before the file is complete: wait for its size to reach `datasetSize`.
    fn get(&self, cid: &str, max_bytes: usize, timeout: Duration) -> Result<Vec<u8>, BlobError> {
        self.ensure_running()?;
        let f = Scratch::new("blob")?;
        self.call("downloadToUrl", json!([cid, f.path(), false, CHUNK, false, true]))?;
        // The cap is checked on the manifest's size before anything is read into memory.
        let want = self.poll(timeout, |ms| {
            let Some(want) = ms.iter().find(|m| m["cid"] == cid).and_then(|m| m["datasetSize"].as_u64()) else {
                return Ok(None);
            };
            if want as usize > max_bytes {
                return Err(down(format!("content is {want} bytes, cap is {max_bytes}")));
            }
            Ok(std::fs::metadata(&f.0).is_ok_and(|md| md.len() == want).then_some(want))
        })?;
        let b = std::fs::read(&f.0).map_err(|e| down(format!("download of {cid}: {e}")))?;
        if b.len() as u64 != want {
            return Err(down(format!("download of {cid}: {} bytes, manifest says {want}", b.len())));
        }
        Ok(b)
    }

    fn pin(&self, cid: &str) -> Result<(), BlobError> {
        self.ensure_running()?;
        self.call("fetch", json!([cid, false, true]))?;
        if truthy(&self.call("exists", json!([cid]))?) {
            Ok(())
        } else {
            Err(down(format!("{cid} is not on this node after fetch")))
        }
    }
}

/// The real node: `storage_module` through the module host (`PluginProxy` of the Rust SDK).
#[cfg(not(test))]
pub use live::Live;

#[cfg(not(test))]
mod live {
    use super::*;
    use logos_rust_sdk::{LogosModuleSDK, PluginProxy};
    use std::sync::OnceLock;

    /// The proxy, made on the first call.
    #[derive(Default)]
    pub struct Live(OnceLock<PluginProxy>);

    impl Node for Live {
        fn call(&self, method: &str, args: Value, limit: Duration) -> Result<Value, String> {
            let p = self.0.get_or_init(|| LogosModuleSDK::new().plugin("storage_module"));
            value_of(p.call_json_with_timeout(method, &args, limit).map_err(|e| e.to_string())?)
        }
    }
}

// The module keeps one node: the start-up state is made once.
impl<N: Node> Blobs for &'static ModuleBlobs<N> {
    fn put(&self, b: &[u8]) -> Result<Cid, BlobError> { (**self).put(b) }
    fn get(&self, c: &str, m: usize, t: Duration) -> Result<Vec<u8>, BlobError> { (**self).get(c, m, t) }
    fn pin(&self, c: &str) -> Result<(), BlobError> { (**self).pin(c) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use registry_sdk::storage::Blobs;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

    /// A scripted `storage_module` that answers like v3.0.2 and, like the module host, delivers no
    /// `...Done` event while a call of ours is running. `downloadToUrl` writes half the file; the
    /// rest lands on the second `manifests` poll, so a reader must wait for `datasetSize`.
    struct Mock {
        calls: Mutex<Vec<String>>,
        running: AtomicBool,
        /// Bytes `downloadToUrl` writes; `None` means the download never completes (a timeout).
        content: Option<Vec<u8>>,
        target: Mutex<Option<String>>,
        polls: AtomicU32,
        uploaded: Mutex<Option<String>>,
    }
    impl Mock {
        fn new(running: bool, content: Option<&[u8]>) -> Self {
            Self {
                calls: Default::default(), running: running.into(), content: content.map(<[u8]>::to_vec),
                target: Default::default(), polls: AtomicU32::new(0), uploaded: Default::default(),
            }
        }
        fn log(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }
    }
    impl Node for Mock {
        fn call(&self, method: &str, args: Value, _: Duration) -> Result<Value, String> {
            self.calls.lock().unwrap().push(method.into());
            Ok(match method {
                "isRunning" => json!(self.running.load(Ordering::SeqCst)),
                "loadConfigOrDefault" => json!("{\"nat\":\"auto\"}"),
                "init" => json!(true),
                "start" => {
                    self.running.store(true, Ordering::SeqCst);
                    json!(true)
                }
                "uploadUrl" => {
                    assert_eq!(args[1], 65536, "chunk is a constant");
                    assert_eq!(args[2], true, "advertise is a constant");
                    let name = std::path::Path::new(args[0].as_str().unwrap()).file_name().unwrap();
                    *self.uploaded.lock().unwrap() = Some(name.to_str().unwrap().into());
                    json!("0")
                }
                "downloadToUrl" => {
                    assert_eq!(args.as_array().unwrap()[2..], [json!(false), json!(65536), json!(false), json!(true)]);
                    let path = args[1].as_str().unwrap().to_string();
                    if let Some(c) = &self.content {
                        std::fs::write(&path, &c[..c.len() / 2]).unwrap();
                    }
                    *self.target.lock().unwrap() = Some(path);
                    self.polls.store(0, Ordering::SeqCst);
                    json!("0")
                }
                "manifests" => {
                    let mut out = vec![];
                    if let Some(f) = self.uploaded.lock().unwrap().clone() {
                        out.push(json!({"cid": "zCID", "filename": f, "datasetSize": 3}));
                    }
                    if let (Some(c), Some(p)) = (&self.content, self.target.lock().unwrap().as_ref()) {
                        if self.polls.fetch_add(1, Ordering::SeqCst) == 1 {
                            std::fs::write(p, c).unwrap();
                        }
                        out.push(json!({"cid": "zCID", "filename": "x", "datasetSize": c.len()}));
                    }
                    json!(out)
                }
                "fetch" => json!(true),
                "exists" => json!(true),
                m => return Err(format!("unexpected {m}")),
            })
        }
    }

    const T: Duration = Duration::from_millis(500);

    /// The failure seen in logoscore: no `storageDownloadDone` reaches a method that blocks. `get`
    /// must finish from plain calls alone, and only once the file is whole.
    #[test]
    fn get_completes_without_any_done_event_and_waits_for_the_whole_file() {
        let b = ModuleBlobs::new(Mock::new(true, Some(b"{\"name\":\"counter\"}")));
        assert_eq!(b.get("zCID", 1024, T).unwrap(), b"{\"name\":\"counter\"}");
        let log = b.node.log();
        assert_eq!(log[..2], ["isRunning", "downloadToUrl"]);
        assert!(log[2..].iter().all(|m| m == "manifests") && log.len() >= 4, "{log:?}");
    }

    #[test]
    fn get_that_never_completes_is_unresolvable_timeout() {
        let b = ModuleBlobs::new(Mock::new(true, None));
        assert_eq!(b.get("zCID", 1024, T), Err(BlobError::Unresolvable("timeout".into())));
    }

    #[test]
    fn get_refuses_content_over_the_cap() {
        let b = ModuleBlobs::new(Mock::new(true, Some(&[0u8; 100])));
        assert!(matches!(b.get("zCID", 99, T), Err(BlobError::Unresolvable(r)) if r.contains("cap is 99")));
    }

    #[test]
    fn a_node_that_is_down_is_started_once() {
        let b = ModuleBlobs::new(Mock::new(false, Some(b"xy")));
        b.get("zCID", 8, T).unwrap();
        let log = b.node.log();
        assert_eq!(log.iter().filter(|m| *m == "start").count(), 1);
        assert!(log.iter().position(|m| m == "init") < log.iter().position(|m| m == "start"));
        b.get("zCID", 8, T).unwrap();
        assert_eq!(b.node.log().iter().filter(|m| *m == "start").count(), 1);
    }

    #[test]
    fn a_failed_start_is_held_and_not_retried_at_once() {
        struct Dead(Mutex<u32>);
        impl Node for Dead {
            fn call(&self, _: &str, _: Value, _: Duration) -> Result<Value, String> {
                *self.0.lock().unwrap() += 1;
                Err("no host".into())
            }
        }
        let b = ModuleBlobs::new(Dead(Mutex::new(0)));
        assert!(matches!(b.pin("zCID"), Err(BlobError::Unresolvable(r)) if r.contains("no host")));
        let asked = *b.node.0.lock().unwrap();
        assert!(matches!(b.pin("zCID"), Err(BlobError::Unresolvable(_))));
        assert_eq!(*b.node.0.lock().unwrap(), asked, "the hold answers without a new call");
    }

    #[test]
    fn put_takes_the_cid_from_the_manifest_of_its_file_and_pin_checks_exists() {
        let b = ModuleBlobs::new(Mock::new(true, None));
        assert_eq!(b.put(b"idl").unwrap(), "zCID");
        b.pin("zCID").unwrap();
        assert_eq!(b.node.log().iter().filter(|m| *m == "fetch").count(), 1);
    }

    #[test]
    fn value_of_unwraps_a_result() {
        assert_eq!(value_of(json!({"success": false, "error": "no"})), Err("no".into()));
        assert_eq!(value_of(json!({"success": true, "value": 7})), Ok(json!(7)));
        assert_eq!(value_of(json!(true)), Ok(json!(true)));
    }

    /// `ModuleBlobs` with the SDK's 10 s wait cut to `T`, so a timeout test runs fast.
    struct Short(ModuleBlobs<Mock>);
    impl Blobs for Short {
        fn put(&self, b: &[u8]) -> Result<Cid, BlobError> { self.0.put(b) }
        fn get(&self, c: &str, m: usize, _: Duration) -> Result<Vec<u8>, BlobError> { self.0.get(c, m, T) }
        fn pin(&self, c: &str) -> Result<(), BlobError> { self.0.pin(c) }
    }

    /// What `getIdl` runs inside the module: `fetch_idl_at` over `ModuleBlobs`.
    #[test]
    fn getidl_through_a_mocked_storage_module_is_available_and_a_timeout_is_unresolvable() {
        use registry_core::{AccountId, BuildConfig, Entry, Kind, LAYOUT};
        use registry_sdk::{idl::fetch_idl_at, idl_sha256, IdlStatus};
        let idl = br#"{"name":"counter"}"#;
        let e = Entry {
            layout: LAYOUT, kind: Kind::Deployer, program: AccountId([1; 32]), image_id: [2; 32], author: AccountId([3; 32]),
            name: "n".into(), version: "1".into(), author_label: "a".into(), description: "d".into(), tags: vec![],
            idl_cid: "zCID".into(), idl_sha256: idl_sha256(idl).unwrap(), source_url: String::new(),
            source_commit: "c".into(), source_cid: None, source_sha256: None,
            build: BuildConfig { builder: "b".into(), manifest_path: "m".into(), bin: "x".into(), features: String::new(), locked: true },
            listing_cid: String::new(), listing_sha256: [0; 32],
            registered_at_ms: 0, updated_at_ms: 0, revision: 0, seq: 0, prev_global: None, prev_by_author: None, prev_third_party: None,
        };
        let ok = Short(ModuleBlobs::new(Mock::new(true, Some(idl))));
        let got = fetch_idl_at(Some(&ok), &e, None);
        assert!(matches!(&got, IdlStatus::Available(v) if v["name"] == "counter"), "{got:?}");
        let slow = Short(ModuleBlobs::new(Mock::new(true, None)));
        let got = fetch_idl_at(Some(&slow), &e, None);
        assert!(matches!(&got, IdlStatus::Unresolvable(r) if r == "timeout"), "{got:?}");
        // The same bytes under another hash: the node answers, the check on chain fails.
        let bad = Short(ModuleBlobs::new(Mock::new(true, Some(b"{\"name\":\"other\"}"))));
        assert!(matches!(fetch_idl_at(Some(&bad), &e, None), IdlStatus::HashMismatch));
    }
}
