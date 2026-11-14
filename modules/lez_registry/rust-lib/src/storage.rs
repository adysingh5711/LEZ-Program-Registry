//! `ModuleBlobs`: the `Blobs` transport of the Core Module inside Basecamp (ADR-15). It calls
//! `storage_module` in process through the module host. The UI never talks to storage: it calls us.
//!
//! The wire is the one of `CtlBlobs` (same method names, chunk 65536, advertise on, a file named by
//! its SHA-256), except that results come as the events `storageUploadDone` and `storageDownloadDone`
//! instead of polling `manifests`. The host calls sit behind the small `Node` trait, so the logic
//! runs in a unit test against a script. The real `Live` node is built only outside tests: its
//! `lp_*` symbols exist only in the plugin link.
//!
//! Shape taken from Pukaar's storage bridge (field-study), cut down to read IDLs: no reseed list, no
//! node data dir of our own. A node that is not running is started with the module's default config,
//! once per `HOLD`.

use registry_sdk::storage::{BlobError, Blobs, Cid, CHUNK};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

/// A plain call answers fast or not at all.
const CALL: Duration = Duration::from_secs(10);
/// `init`, `start` and the wait for `isRunning` on a cold node.
const START: Duration = Duration::from_secs(60);
/// After a failed start: do not ask a dead Storage again at every call.
const HOLD: Duration = Duration::from_secs(30);
/// Events kept while nobody waits for them (the shared module also emits other callers' events).
const MAX_EVENTS: usize = 64;

/// One call into `storage_module`, and its `...Done` events.
pub trait Node: Send + Sync {
    /// The unwrapped `value` of a call (`{"success","value","error"}` is the shape of a `result` method).
    fn call(&self, method: &str, args: Value, limit: Duration) -> Result<Value, String>;
    /// The oldest `kind` ("upload" or "download") event, or `Err("timeout")`.
    fn wait(&self, kind: &str, limit: Duration) -> Result<Value, String>;
    /// Drop `kind` events that arrived before this transfer started.
    fn clear(&self, kind: &str);
}

/// Events by kind, oldest first. `wait` blocks on a condvar.
#[derive(Default)]
pub struct Events {
    queue: Mutex<VecDeque<(&'static str, Value)>>,
    arrived: Condvar,
}

impl Events {
    pub fn push(&self, kind: &'static str, v: Value) {
        let mut q = self.queue.lock().unwrap();
        if q.len() >= MAX_EVENTS {
            q.pop_front();
        }
        q.push_back((kind, v));
        self.arrived.notify_all();
    }

    pub fn clear(&self, kind: &str) {
        self.queue.lock().unwrap().retain(|(k, _)| *k != kind);
    }

    pub fn wait(&self, kind: &str, limit: Duration) -> Result<Value, String> {
        let end = Instant::now() + limit;
        let mut q = self.queue.lock().unwrap();
        loop {
            if let Some(i) = q.iter().position(|(k, _)| *k == kind) {
                return Ok(q.remove(i).expect("position found").1);
            }
            let left = end.checked_duration_since(Instant::now()).ok_or("timeout")?;
            q = self.arrived.wait_timeout(q, left).unwrap().0;
        }
    }
}

/// `{"success", "value", "error"}` is the answer of a `result` method. Anything else is the value.
pub fn value_of(v: Value) -> Result<Value, String> {
    match v.get("success") {
        Some(Value::Bool(false)) => Err(v["error"].as_str().unwrap_or("refused").to_string()),
        Some(_) => Ok(v.get("value").cloned().unwrap_or(Value::Null)),
        None => Ok(v),
    }
}

/// The payload of a Storage event: one JSON string (the contract says `payload: tstr`), or an object.
pub fn payload(data: &Value) -> Option<Value> {
    let first = data.as_array().and_then(|a| a.first()).unwrap_or(data);
    match first {
        Value::String(s) => serde_json::from_str(s).ok(),
        Value::Object(_) => Some(first.clone()),
        _ => None,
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

    /// The `...Done` event, or `Unresolvable("timeout")`. A `success: false` event gives its error.
    fn done(&self, kind: &str, limit: Duration) -> Result<Value, BlobError> {
        let ev = self.node.wait(kind, limit).map_err(down)?;
        match ev["success"].as_bool() {
            Some(false) => Err(down(format!("storage {kind}: {}", ev["error"].as_str().unwrap_or("failed")))),
            _ => Ok(ev),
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
        let f = Scratch::new(&hex::encode(Sha256::digest(bytes)))?;
        std::fs::write(&f.0, bytes).map_err(|e| down(format!("temp file: {e}")))?;
        self.node.clear("upload");
        self.call("uploadUrl", json!([f.path(), CHUNK, true]))?;
        let done = self.done("upload", START)?;
        done["cid"].as_str().map(Into::into).ok_or_else(|| down("storage upload: no CID in the answer".into()))
    }

    fn get(&self, cid: &str, max_bytes: usize, timeout: Duration) -> Result<Vec<u8>, BlobError> {
        self.ensure_running()?;
        let f = Scratch::new("blob")?;
        self.node.clear("download");
        self.call("downloadToUrl", json!([cid, f.path(), false, CHUNK, false, true]))?;
        self.done("download", timeout)?;
        // The cap is checked on the file's size before it is read into memory.
        let len = std::fs::metadata(&f.0).map_err(|e| down(format!("download of {cid}: {e}")))?.len();
        if len as usize > max_bytes {
            return Err(down(format!("content is {len} bytes, cap is {max_bytes}")));
        }
        std::fs::read(&f.0).map_err(|e| down(format!("download of {cid}: {e}")))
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
    use std::sync::{Arc, OnceLock};

    #[derive(Default)]
    pub struct Live(OnceLock<Result<(PluginProxy, Arc<Events>), String>>);

    impl Live {
        /// The proxy and the events, made on the first call: subscribe to the two `...Done` events,
        /// one thread each (a subscription is an iterator). A failure is kept and reported by every call.
        fn ready(&self) -> Result<&(PluginProxy, Arc<Events>), String> {
            self.0
                .get_or_init(|| {
                    let mut proxy = LogosModuleSDK::new().plugin("storage_module");
                    let events = Arc::new(Events::default());
                    for (name, kind) in [("storageUploadDone", "upload"), ("storageDownloadDone", "download")] {
                        let sub = proxy.on(name).map_err(|e| format!("subscribe {name}: {e}"))?;
                        let events = events.clone();
                        std::thread::spawn(move || {
                            for ev in sub {
                                if let Some(v) = payload(&ev.data) {
                                    events.push(kind, v);
                                }
                            }
                        });
                    }
                    Ok((proxy, events))
                })
                .as_ref()
                .map_err(Clone::clone)
        }
    }

    impl Node for Live {
        fn call(&self, method: &str, args: Value, limit: Duration) -> Result<Value, String> {
            let r = self.ready()?.0.call_json_with_timeout(method, &args, limit).map_err(|e| e.to_string())?;
            value_of(r)
        }
        fn wait(&self, kind: &str, limit: Duration) -> Result<Value, String> {
            self.ready()?.1.wait(kind, limit)
        }
        fn clear(&self, kind: &str) {
            if let Ok((_, ev)) = self.ready() {
                ev.clear(kind)
            }
        }
    }
}

// The module keeps one node: the subscriptions and the start-up state are made once.
impl<N: Node> Blobs for &'static ModuleBlobs<N> {
    fn put(&self, b: &[u8]) -> Result<Cid, BlobError> { (**self).put(b) }
    fn get(&self, c: &str, m: usize, t: Duration) -> Result<Vec<u8>, BlobError> { (**self).get(c, m, t) }
    fn pin(&self, c: &str) -> Result<(), BlobError> { (**self).pin(c) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use registry_sdk::storage::Blobs;
    use std::sync::atomic::{AtomicBool, Ordering};

    /// A scripted `storage_module`: records calls, answers like v3.0.2, and writes the downloaded file.
    struct Mock {
        calls: Mutex<Vec<String>>,
        running: AtomicBool,
        events: Events,
        /// Bytes `downloadToUrl` writes; `None` means the event never comes (a timeout).
        content: Option<Vec<u8>>,
    }
    impl Mock {
        fn new(running: bool, content: Option<&[u8]>) -> Self {
            Self { calls: Default::default(), running: running.into(), events: Events::default(), content: content.map(<[u8]>::to_vec) }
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
                    self.events.push("upload", json!({"success": true, "sessionId": "0", "cid": "zCID"}));
                    json!("0")
                }
                "downloadToUrl" => {
                    assert_eq!(args.as_array().unwrap()[2..], [json!(false), json!(65536), json!(false), json!(true)]);
                    if let Some(c) = &self.content {
                        std::fs::write(args[1].as_str().unwrap(), c).unwrap();
                        self.events.push("download", json!({"success": true, "sessionId": "0"}));
                    }
                    json!("0")
                }
                "fetch" => json!(true),
                "exists" => json!(true),
                m => return Err(format!("unexpected {m}")),
            })
        }
        fn wait(&self, kind: &str, limit: Duration) -> Result<Value, String> {
            self.events.wait(kind, limit)
        }
        fn clear(&self, kind: &str) {
            self.events.clear(kind)
        }
    }

    const T: Duration = Duration::from_millis(200);

    #[test]
    fn get_returns_the_downloaded_bytes() {
        let b = ModuleBlobs::new(Mock::new(true, Some(b"{\"name\":\"counter\"}")));
        assert_eq!(b.get("zCID", 1024, T).unwrap(), b"{\"name\":\"counter\"}");
        assert_eq!(b.node.log(), ["isRunning", "downloadToUrl"]);
    }

    #[test]
    fn get_without_the_done_event_is_unresolvable_timeout() {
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
        let b = ModuleBlobs::new(Mock::new(false, Some(b"x")));
        b.get("zCID", 8, T).unwrap();
        b.get("zCID", 8, T).unwrap();
        let log = b.node.log();
        assert_eq!(log.iter().filter(|m| *m == "start").count(), 1);
        assert!(log.iter().position(|m| m == "init") < log.iter().position(|m| m == "start"));
    }

    #[test]
    fn a_failed_start_is_held_and_not_retried_at_once() {
        struct Dead(Mutex<u32>);
        impl Node for Dead {
            fn call(&self, _: &str, _: Value, _: Duration) -> Result<Value, String> {
                *self.0.lock().unwrap() += 1;
                Err("no host".into())
            }
            fn wait(&self, _: &str, _: Duration) -> Result<Value, String> { Err("timeout".into()) }
            fn clear(&self, _: &str) {}
        }
        let b = ModuleBlobs::new(Dead(Mutex::new(0)));
        assert!(matches!(b.pin("zCID"), Err(BlobError::Unresolvable(r)) if r.contains("no host")));
        let asked = *b.node.0.lock().unwrap();
        assert!(matches!(b.pin("zCID"), Err(BlobError::Unresolvable(_))));
        assert_eq!(*b.node.0.lock().unwrap(), asked, "the hold answers without a new call");
    }

    #[test]
    fn put_takes_the_cid_from_the_upload_event_and_pin_checks_exists() {
        let b = ModuleBlobs::new(Mock::new(true, None));
        assert_eq!(b.put(b"idl").unwrap(), "zCID");
        b.pin("zCID").unwrap();
        assert_eq!(b.node.log().iter().filter(|m| *m == "fetch").count(), 1);
    }

    #[test]
    fn done_events_decode_from_a_json_string_payload() {
        assert_eq!(payload(&json!(["{\"cid\":\"zA\",\"success\":true}"])).unwrap()["cid"], "zA");
        assert_eq!(payload(&json!({"cid": "zB"})).unwrap()["cid"], "zB");
        assert_eq!(value_of(json!({"success": false, "error": "no"})), Err("no".into()));
        assert_eq!(value_of(json!({"success": true, "value": 7})), Ok(json!(7)));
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
        use registry_core::{AccountId, BuildConfig, Entry, Kind};
        use registry_sdk::{idl::fetch_idl_at, idl_sha256, IdlStatus};
        let idl = br#"{"name":"counter"}"#;
        let e = Entry {
            layout: 1, kind: Kind::Deployer, program: AccountId([1; 32]), image_id: [2; 32], author: AccountId([3; 32]),
            name: "n".into(), version: "1".into(), author_label: "a".into(), description: "d".into(), tags: vec![],
            idl_cid: "zCID".into(), idl_sha256: idl_sha256(idl).unwrap(), source_url: String::new(),
            source_commit: "c".into(), source_cid: None, source_sha256: None,
            build: BuildConfig { builder: "b".into(), manifest_path: "m".into(), bin: "x".into(), features: String::new(), locked: true },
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
