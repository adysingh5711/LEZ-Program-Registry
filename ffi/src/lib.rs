//! C ABI over the SDK for the Core Module: JSON in, JSON out, two functions.
//!
//! `lpr_call(method, json)` runs one read (or one local setting) and returns a heap string that
//! the caller releases with `lpr_free`. A reply is either a JSON value or a string that starts with
//! `error: `. Nothing here writes to the chain: the Core Module of v1 is read-only (D-6). All rules
//! live in `registry_sdk`; this file parses arguments and renders results.

use registry_core::{Entry, Kind};
use registry_sdk::config::{Id, config_path, parse_id};
use registry_sdk::loader::read_header;
use registry_sdk::{
    Blobs, Chain, Config, CtlBlobs, Freshness, ICON_SIZES, Icon, IdlStatus, Mark, Query, Resolved,
    Row, RpcChain, Source, TrustState, by_author, cached_icon, fetch_listing, find_entry,
    freshness_name, icon_rgba, kind_name, listing_cache_dir, local_result, resolve_or_cache,
    result_for, result_json, rows, set_mark, store_icon, third_party, trust_state,
};
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;
use std::sync::{LazyLock, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

/// Every method name `lpr_call` accepts.
pub const METHODS: [&str; 11] = [
    "resolveProgram",
    "getIdl",
    "listEntries",
    "searchEntries",
    "entriesByAuthor",
    "thirdPartyEntries",
    "localMark",
    "setLocalMark",
    "getConfig",
    "setConfig",
    "getListing",
];

/// Run one method. Returns the JSON reply or an `error: ...` string.
///
/// # Safety
/// `method` and `json` must each be null or a valid NUL-terminated string. `json` may be null (no
/// arguments). The result is null only when allocation fails, and must be passed to [`lpr_free`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpr_call(method: *const c_char, json: *const c_char) -> *mut c_char {
    let reply = guarded(|| {
        // SAFETY: the caller promises valid NUL-terminated strings (see above).
        let (method, json) = unsafe { (read(method), read(json)) };
        match (method, json) {
            (Some(Ok(m)), None) => call(&m, "{}"),
            (Some(Ok(m)), Some(Ok(j))) => call(&m, &j),
            (None, _) => "error: method is null".into(),
            _ => "error: arguments must be UTF-8".into(),
        }
    });
    to_c(&reply)
}

/// Release a string returned by [`lpr_call`]. Null is accepted and ignored.
///
/// # Safety
/// `s` must be null or a pointer returned by `lpr_call` that has not been freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpr_free(s: *mut c_char) {
    if !s.is_null() {
        // SAFETY: allocated by `CString::into_raw` in `to_c`, freed once.
        drop(unsafe { CString::from_raw(s) });
    }
}

/// A panic must not unwind across the C boundary: it becomes `error: internal`.
fn guarded(f: impl FnOnce() -> String) -> String {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| "error: internal".into())
}

/// `None` for a null pointer, else the string or its UTF-8 error.
unsafe fn read(p: *const c_char) -> Option<Result<String, std::str::Utf8Error>> {
    // SAFETY: forwarded from the callers' contract.
    (!p.is_null()).then(|| unsafe { CStr::from_ptr(p) }.to_str().map(str::to_owned))
}

fn to_c(s: &str) -> *mut c_char {
    CString::new(s.replace('\0', "\u{fffd}")).map_or(ptr::null_mut(), CString::into_raw)
}

/// The reply text for one method call. Public so Rust callers and tests skip the C strings.
pub fn call(method: &str, input: &str) -> String {
    call_with(method, input, &|cfg| Box::new(CtlBlobs::new(cfg)))
}

/// [`call`] with the blob transport chosen by the caller. The Core Module passes its `storage_module` client.
pub fn call_with(method: &str, input: &str, blobs: &dyn Fn(&Config) -> Box<dyn Blobs>) -> String {
    if !METHODS.contains(&method) {
        return format!("error: unknown method `{method}`");
    }
    let args: Value = match if input.trim().is_empty() {
        Ok(json!({}))
    } else {
        serde_json::from_str(input)
    } {
        Ok(v @ Value::Object(_)) => v,
        Ok(_) => return "error: arguments must be a JSON object".into(),
        Err(e) => return format!("error: bad JSON: {e}"),
    };
    let r = match method {
        "getConfig" => get_config(),
        "setConfig" => set_config(&args),
        // No chain read: the pointer comes from a row the caller already holds.
        "getListing" => {
            load_config().and_then(|cfg| get_listing(&GATE, Some(blobs(&cfg).as_ref()), &args))
        }
        _ => load_config().and_then(|cfg| {
            let chain = RpcChain::new(&cfg.sequencer_url).map_err(|e| e.to_string())?;
            dispatch(&chain, Some(blobs(&cfg).as_ref()), &cfg, method, &args)
        }),
    };
    match r {
        Ok(v) => v.to_string(),
        Err(e) => format!("error: {e}"),
    }
}

/// The chain methods, on any chain (a test passes a `MemChain`).
pub fn dispatch(
    chain: &impl Chain,
    blobs: Option<&dyn Blobs>,
    cfg: &Config,
    method: &str,
    args: &Value,
) -> Result<Value, String> {
    match method {
        "resolveProgram" => {
            let (r, src) = resolve(chain, blobs, cfg, args)?;
            let result = result_for(cfg, &r).map_err(|e| e.to_string())?;
            Ok(resolved_json(&r, src, result.as_ref()))
        }
        "getIdl" => {
            let (r, src) = resolve(chain, blobs, cfg, args)?;
            Ok(json!({"idl": idl_json(&r.idl), "source": source_json(src)}))
        }
        "listEntries" => {
            let (rows, src) =
                rows(chain, cfg, full(args), &Query::default()).map_err(|e| e.to_string())?;
            Ok(rows_json(&rows, src))
        }
        "searchEntries" => {
            let q = Query {
                name: text(args, "name")?,
                author: text(args, "author")?,
                tag: text(args, "tag")?,
            };
            if q.name.is_none() && q.author.is_none() && q.tag.is_none() {
                return Err("give name, author or tag (use listEntries for everything)".into());
            }
            let (rows, src) = rows(chain, cfg, full(args), &q).map_err(|e| e.to_string())?;
            Ok(rows_json(&rows, src))
        }
        "entriesByAuthor" => {
            let es = by_author(chain, cfg, id(args, "author")?).map_err(|e| e.to_string())?;
            Ok(entries_json(&es))
        }
        "thirdPartyEntries" => {
            let es = third_party(chain, cfg, id(args, "program")?).map_err(|e| e.to_string())?;
            Ok(entries_json(&es))
        }
        "getListing" => get_listing(&GATE, blobs, args),
        "localMark" => {
            let (freshness, result) = match text(args, "author")? {
                // A third-party entry is read live: it has no cache fallback.
                Some(_) => {
                    let author = id(args, "author")?;
                    let program = id(args, "program")?;
                    let e = find_entry(chain, cfg, Kind::ThirdParty, program, author)
                        .map_err(|e| e.to_string())?;
                    let header = read_header(chain, program).map_err(|e| e.to_string())?;
                    match (e, header) {
                        (Some(e), Some(h)) => {
                            let f = if h.image_id == e.image_id {
                                Freshness::Fresh
                            } else {
                                Freshness::Stale
                            };
                            let m = local_result(cfg, &e, h.image_id).map_err(|e| e.to_string())?;
                            (Some(f), m)
                        }
                        _ => (None, None),
                    }
                }
                None => {
                    let (r, _) = resolve(chain, blobs, cfg, args)?;
                    let m = result_for(cfg, &r).map_err(|e| e.to_string())?;
                    (r.freshness, m)
                }
            };
            let state = trust_state(freshness, result.as_ref());
            // `mark` keeps its meaning: a current match only.
            let mark = result.as_ref().filter(|m| m.verdict == TrustState::Match);
            Ok(json!({
                "mark": mark.map(|m| json!({"image_id": m.image_id, "commit": m.commit, "builder": m.builder, "at_ms": m.at_ms})),
                "verdict": state.name(),
                "result": result.as_ref().map(result_json),
            }))
        }
        "setLocalMark" => {
            // The caller asserts a `verify` run matched. The mark is local to this machine (ADR-19).
            let (r, _) = resolve(chain, blobs, cfg, args)?;
            let e = r
                .entry
                .filter(|_| r.freshness == Some(Freshness::Fresh))
                .ok_or("no fresh entry to mark for that program")?;
            let at = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as u64);
            let m = set_mark(cfg, &e, at).map_err(|e| e.to_string())?;
            Ok(
                json!({"mark": {"image_id": m.image_id, "commit": m.commit, "builder": m.builder, "at_ms": m.at_ms}}),
            )
        }
        _ => Err(format!("unknown method `{method}`")),
    }
}

fn resolve(
    chain: &impl Chain,
    blobs: Option<&dyn Blobs>,
    cfg: &Config,
    args: &Value,
) -> Result<(Resolved, Source), String> {
    resolve_or_cache(chain, blobs, cfg, id(args, "program")?).map_err(|e| e.to_string())
}

/// No config file yet gives the testnet profile, as in the CLI.
fn load_config() -> Result<Config, String> {
    match config_path() {
        Some(p) if p.exists() => Config::load(&p).map_err(|e| format!("{}: {e}", p.display())),
        _ => Ok(Config::testnet()),
    }
}

fn get_config() -> Result<Value, String> {
    let cfg = load_config()?;
    Ok(json!({"config": cfg, "config_path": config_path()}))
}

/// Merge the given fields into the config and save it. Unknown keys and bad values are refused.
fn set_config(args: &Value) -> Result<Value, String> {
    let path = config_path().ok_or("no $HOME or $XDG_CONFIG_HOME for the config file")?;
    let cfg = load_config()?;
    let mut j = serde_json::to_value(&cfg).map_err(|e| e.to_string())?;
    let fields = j.as_object_mut().expect("config is an object");
    for (k, v) in args.as_object().expect("checked by call") {
        if !fields.contains_key(k) {
            let known: Vec<&str> = fields.keys().map(String::as_str).collect();
            return Err(format!("unknown key `{k}`; keys: {}", known.join(", ")));
        }
        fields.insert(k.clone(), v.clone());
    }
    let new: Config = serde_json::from_value(j).map_err(|e| e.to_string())?;
    new.save(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    // A new storage setup is a new chance for a listing that failed twice.
    GATE.clear();
    Ok(json!({"config": new, "config_path": path}))
}

fn text(args: &Value, key: &str) -> Result<Option<String>, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(format!("`{key}` must be a string")),
    }
}

fn id(args: &Value, key: &str) -> Result<Id, String> {
    let s = text(args, key)?.ok_or_else(|| format!("missing `{key}`"))?;
    parse_id(&s).ok_or_else(|| format!("`{key}` is not a 32-byte base58 id: {s}"))
}

fn b58(id: &[u8; 32]) -> String {
    bs58::encode(id).into_string()
}

fn source_json(s: Source) -> Value {
    match s {
        Source::Live => json!("live"),
        Source::Cache { age_secs } => json!({"cache_age_secs": age_secs}),
    }
}

fn idl_json(s: &IdlStatus) -> Value {
    match s {
        IdlStatus::Available(v) => json!({"status": "available", "idl": v}),
        IdlStatus::Unresolvable(r) => json!({"status": "unresolvable", "reason": r}),
        IdlStatus::HashMismatch => {
            json!({"status": "hash-mismatch", "reason": "content does not match the on-chain SHA-256"})
        }
        IdlStatus::ParseError(r) => json!({"status": "parse-error", "reason": r}),
        IdlStatus::NotConfigured => {
            json!({"status": "not-configured", "reason": "no storage client configured"})
        }
    }
}

fn entry_json(e: &Entry) -> Value {
    json!({
        "kind": kind_name(e.kind), "program": b58(&e.program.0), "author": b58(&e.author.0), "name": e.name, "version": e.version,
        "author_label": e.author_label, "description": e.description, "tags": e.tags, "image_id": hex::encode(e.image_id),
        "idl_cid": e.idl_cid, "idl_sha256": hex::encode(e.idl_sha256),
        "listing_cid": e.listing_cid, "listing_sha256": listing_sha_hex(e), "icon_cached": icon_cached(e), "source_url": e.source_url, "source_commit": e.source_commit,
        "source_cid": e.source_cid, "source_sha256": e.source_sha256.map(hex::encode),
        "build": {"builder": e.build.builder, "manifest_path": e.build.manifest_path, "bin": e.build.bin, "features": e.build.features, "locked": e.build.locked},
        "registered_at_ms": e.registered_at_ms, "updated_at_ms": e.updated_at_ms, "revision": e.revision, "seq": e.seq,
    })
}

/// Empty string when the entry names no listing (its hash is then 32 zero bytes).
fn listing_sha_hex(e: &Entry) -> String {
    if e.listing_cid.is_empty() {
        String::new()
    } else {
        hex::encode(e.listing_sha256)
    }
}

/// One stat: the icon is in the cache, so `getListing` will answer it with no storage call.
/// A list call and `resolveProgram` never fetch a listing, and never carry pixels.
fn icon_cached(e: &Entry) -> bool {
    !e.listing_cid.is_empty() && cached_icon(&e.listing_sha256).is_some()
}

/// What a reader remembers about one listing pointer for the session.
type Memo = (u8, Value);

/// The listing fetch gate: one fetch at a time (the lock is held for the whole fetch), and a
/// pointer that failed twice is answered from memory with no I/O until the config changes.
pub struct Gate(Mutex<HashMap<String, Memo>>);

/// Failures of one pointer before the core stops asking storage.
const TRIES: u8 = 2;
/// Largest side of the icon in a reply: 128 x 128 x 4 bytes is 87 384 base64 characters.
const ICON_SIDE: u32 = 128;

static GATE: LazyLock<Gate> = LazyLock::new(Gate::default);

impl Gate {
    fn map(&self) -> std::sync::MutexGuard<'_, HashMap<String, Memo>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn clear(&self) {
        self.map().clear();
    }
}

impl Default for Gate {
    fn default() -> Self {
        Self(Mutex::new(HashMap::new()))
    }
}

/// `getListing {cid, sha256, size?}`: the listing a row points at, no chain read. Every failure is
/// a status word with a fixed sentence (never an error string), and an icon failure keeps the text.
/// `icon` is `{w, h, rgba}`: 8-bit RGBA, straight alpha, base64, at most `size` pixels wide (32, 64
/// or 128, default 128) and never larger than the source. The host sandbox of Basecamp blocks every
/// image URL (spike A0), so the UI draws these pixels on a Canvas.
pub fn get_listing(gate: &Gate, blobs: Option<&dyn Blobs>, args: &Value) -> Result<Value, String> {
    let size = match args.get("size") {
        None | Some(Value::Null) => ICON_SIDE,
        Some(v) => v
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| ICON_SIZES.contains(n))
            .ok_or("`size` must be 32, 64 or 128")?,
    };
    let cid = text(args, "cid")?.unwrap_or_default();
    if cid.is_empty() {
        return Ok(listing_reply("none", None, None));
    }
    let sha = text(args, "sha256")?
        .and_then(|h| hex::decode(h).ok())
        .and_then(|b| <[u8; 32]>::try_from(b).ok())
        .ok_or("`sha256` must be 64 hex characters")?;
    let mut seen = gate.map();
    let key = cid.clone();
    if let Some((n, reply)) = seen.get(&key)
        && *n >= TRIES
    {
        return Ok(reply.clone());
    }
    let dir = listing_cache_dir(
        std::env::var("XDG_CACHE_HOME").ok(),
        std::env::var("HOME").ok(),
    );
    let cached = cached_icon(&sha).is_some();
    let (reply, failed) = match fetch_listing(blobs, &cid, &sha) {
        Err(f) => (listing_reply(f.code(), Some(f.sentence()), None), true),
        Ok(None) => (listing_reply("none", None, None), false),
        Ok(Some(l)) => {
            let m = &l.manifest;
            let (icon, status, reason) = match &l.icon {
                Icon::None => (Value::Null, "none", None),
                Icon::Failed(f) => (Value::Null, f.code(), Some(f.icon_sentence())),
                Icon::Verified(raw) => match icon_rgba(raw, size) {
                    Ok(px) => {
                        if !cached && let Some(d) = &dir {
                            // The cache file is for the next session. A write that fails costs nothing.
                            let _ = store_icon(d, &sha, raw);
                        }
                        (
                            json!({"w": px.side, "h": px.side, "rgba": b64(&px.pixels)}),
                            "ok",
                            None,
                        )
                    }
                    Err(f) => (Value::Null, f.code(), Some(f.icon_sentence())),
                },
            };
            let failed = reason.is_some();
            let mut v = listing_reply("available", None, Some(m));
            let o = v["listing"].as_object_mut().expect("object");
            o.insert("icon".into(), icon);
            o.insert("icon_status".into(), status.into());
            o.insert("icon_reason".into(), reason.into());
            o.insert("cached".into(), cached.into());
            (v, failed)
        }
    };
    let n = seen.get(&key).map_or(0, |m| m.0) + u8::from(failed);
    if failed {
        seen.insert(key, (n, reply.clone()));
    } else {
        seen.remove(&key);
    }
    Ok(reply)
}

fn listing_reply(
    status: &str,
    reason: Option<&str>,
    m: Option<&registry_sdk::ListingManifest>,
) -> Value {
    json!({"listing": {
        "status": status, "reason": reason,
        "icon": null, "icon_status": "none", "icon_reason": null,
        "description": m.and_then(|m| m.description.clone()),
        "links": m.map_or(vec![], |m| m.links.iter().map(|l| json!({"label": l.label, "url": l.url, "host": l.host()})).collect()),
        "screenshots": m.map_or(vec![], |m| m.screenshots.iter().map(|s| json!({"cid": s.cid, "sha256": s.sha256, "caption": s.caption})).collect()),
        "cached": false,
    }})
}

/// Standard base64 with padding (the UI decodes it in JS).
fn b64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = c
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= c.len() {
                T[(n >> (18 - 6 * i) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    out
}

fn entries_json(es: &[Entry]) -> Value {
    json!({"count": es.len(), "entries": es.iter().map(entry_json).collect::<Vec<_>>()})
}

/// `full: true` reads every row's entry from the chain instead of trusting the index.
fn full(args: &Value) -> bool {
    args.get("full").and_then(Value::as_bool).unwrap_or(false)
}

fn rows_json(rows: &[Row], src: Source) -> Value {
    let rows: Vec<Value> = rows
        .iter()
        .map(|r| {
            let mut v = entry_json(&r.entry);
            let o = v.as_object_mut().expect("object");
            o.insert("no_program".into(), r.no_program.into());
            // No key: the mark file could not be read, so the client draws no trust mark.
            if let Some(t) = r.verdict {
                o.insert("verdict".into(), t.name().into());
            }
            v
        })
        .collect();
    json!({"source": source_json(src), "count": rows.len(), "entries": rows})
}

fn resolved_json(r: &Resolved, src: Source, result: Option<&Mark>) -> Value {
    let mut o = Map::new();
    o.insert("registered".into(), r.entry.is_some().into());
    o.insert(
        "entry".into(),
        r.entry.as_ref().map_or(Value::Null, entry_json),
    );
    o.insert(
        "kind".into(),
        r.kind.map_or(Value::Null, |k| kind_name(k).into()),
    );
    o.insert("freshness".into(), freshness_name(r.freshness).into());
    o.insert("third_party_count".into(), r.third_party_count.into());
    o.insert("header_immutable".into(), r.header_immutable.into());
    o.insert(
        "unsupported_layout".into(),
        r.unsupported_layout.map_or(Value::Null, Into::into),
    );
    o.insert("idl".into(), idl_json(&r.idl));
    o.insert("source".into(), source_json(src));
    o.insert("label".into(), json!(r.label(result)));
    o.insert(
        "local_result".into(),
        result.map_or(Value::Null, result_json),
    );
    Value::Object(o)
}

#[cfg(test)]
mod tests {
    use super::*;
    use registry_core::{
        AccountId, AccountRecord, BuildConfig, Kind, LAYOUT, Root, State, encode_record,
        handler::root_addr,
    };
    use registry_sdk::chain::MemChain;
    use registry_sdk::loader::LOADER_ID;
    use registry_sdk::storage::MemBlobs;
    use std::sync::Once;

    const REG: Id = [9; 32];
    const P: Id = [5; 32];
    const A: Id = [6; 32];

    /// Point the SDK's config and cache directories at a scratch folder, once, before any test reads them.
    fn env() {
        static ONCE: Once = Once::new();
        ONCE.call_once(|| {
            let d = tempfile::tempdir().expect("tempdir").keep();
            // SAFETY: runs once, before every test body (each calls env() first), so no thread reads the environment yet.
            unsafe {
                std::env::set_var("XDG_CONFIG_HOME", d.join("config"));
                std::env::set_var("XDG_CACHE_HOME", d.join("cache"));
            }
        });
    }

    fn cfg() -> Config {
        Config {
            registry_id: REG,
            ..Config::default()
        }
    }

    fn entry(idl_cid: &str, idl_sha256: [u8; 32]) -> Entry {
        Entry {
            layout: LAYOUT,
            kind: Kind::Deployer,
            program: AccountId(P),
            image_id: [2; 32],
            author: AccountId(A),
            name: "counter".into(),
            version: "1.0.0".into(),
            author_label: "alice".into(),
            description: "d".into(),
            tags: vec!["demo".into()],
            idl_cid: idl_cid.into(),
            idl_sha256,
            listing_cid: String::new(),
            listing_sha256: [0; 32],
            source_url: String::new(),
            source_commit: "abc".into(),
            source_cid: None,
            source_sha256: None,
            build: BuildConfig {
                builder: "b".into(),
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

    /// One registered program `P` by author `A`, fresh loader header, a root with one entry.
    fn plant(c: &MemChain, e: Entry) {
        plant_in(c, REG, e);
    }

    fn plant_in(c: &MemChain, reg: Id, e: Entry) {
        let acct = AccountRecord {
            layout: LAYOUT,
            canonical: Some(e),
            tp_head: None,
            tp_count: 0,
            author_head: None,
            author_count: 0,
        };
        c.set_state(P, reg, encode_record(&State::Account(acct)));
        // loader header: tag 0, image id, first segment, immutable flag
        c.set_state(
            P,
            LOADER_ID,
            [&[0u8][..], &[2; 32], &[1; 32], &[1]].concat(),
        );
        let author = AccountRecord {
            layout: LAYOUT,
            canonical: None,
            tp_head: None,
            tp_count: 0,
            author_head: Some(AccountId(P)),
            author_count: 1,
        };
        c.set_state(A, reg, encode_record(&State::Account(author)));
        let root = Root {
            layout: LAYOUT,
            head: Some(AccountId(P)),
            count: 1,
        };
        c.set_state(
            root_addr(&AccountId(reg)).0,
            reg,
            encode_record(&State::Root(root)),
        );
    }

    fn run(c: &MemChain, blobs: Option<&dyn Blobs>, method: &str, args: Value) -> Value {
        dispatch(c, blobs, &cfg(), method, &args).unwrap_or_else(|e| json!({"error": e}))
    }

    #[test]
    fn every_read_method_answers_from_a_memchain() {
        env();
        let idl = b"{\"name\":\"counter\"}";
        let blobs = MemBlobs::default();
        let cid = blobs.put(idl).unwrap();
        let sha: [u8; 32] = registry_sdk::idl_sha256(idl).unwrap();
        let c = MemChain::default();
        plant(&c, entry(&cid, sha));
        let p = bs58::encode(P).into_string();
        let a = bs58::encode(A).into_string();

        let r = run(&c, Some(&blobs), "resolveProgram", json!({"program": p}));
        assert_eq!(
            (
                r["registered"].clone(),
                r["freshness"].clone(),
                r["kind"].clone()
            ),
            (json!(true), json!("fresh"), json!("deployer"))
        );
        assert_eq!(r["entry"]["name"], "counter");
        assert_eq!(r["idl"]["status"], "available");
        assert_eq!(r["source"], "live");
        assert_eq!(
            (
                r["label"]["kind"].clone(),
                r["label"]["freshness"].clone(),
                r["label"]["verified"].clone()
            ),
            (json!("deployer"), json!("fresh"), json!(false))
        );
        assert!(
            r["label"]["text"]
                .as_str()
                .unwrap()
                .starts_with("counter 1.0.0 by alice | deployer | fresh")
        );

        let r = run(&c, Some(&blobs), "getIdl", json!({"program": p}));
        assert_eq!(r["idl"]["status"], "available");
        assert_eq!(r["idl"]["idl"]["name"], "counter");

        let r = run(&c, Some(&blobs), "listEntries", json!({}));
        assert_eq!(
            (
                r["count"].clone(),
                r["entries"][0]["name"].clone(),
                r["entries"][0]["no_program"].clone()
            ),
            (json!(1), json!("counter"), json!(false))
        );

        let r = run(&c, None, "searchEntries", json!({"name": "COUN"}));
        assert_eq!(r["count"], 1);
        assert_eq!(
            run(&c, None, "searchEntries", json!({"tag": "nope"}))["count"],
            0
        );

        let r = run(&c, None, "entriesByAuthor", json!({"author": a}));
        assert_eq!(
            (r["count"].clone(), r["entries"][0]["program"].clone()),
            (json!(1), json!(p))
        );

        assert_eq!(
            run(&c, None, "thirdPartyEntries", json!({"program": p}))["count"],
            0
        );

        assert_eq!(
            run(&c, None, "localMark", json!({"program": p}))["mark"],
            Value::Null
        );
        let m = run(&c, None, "setLocalMark", json!({"program": p}));
        assert_eq!(m["mark"]["commit"], "abc");
        assert_eq!(
            run(&c, None, "localMark", json!({"program": p}))["mark"]["commit"],
            "abc"
        );
        let r = run(&c, Some(&blobs), "resolveProgram", json!({"program": p}));
        assert_eq!(r["label"]["verified"], true);
    }

    const NINE: [&str; 9] = [
        "verdict",
        "at_ms",
        "image_id",
        "commit",
        "builder",
        "rebuilt_image_id",
        "elf",
        "reason",
        "reason_text",
    ];

    #[test]
    fn the_reply_carries_the_six_trust_states() {
        use registry_sdk::marks::{Outcome, Reason, TrustState as T, set_result};
        env();
        let reg: Id = [0x77; 32];
        let cfg = Config {
            registry_id: reg,
            ..Config::default()
        };
        let c = MemChain::default();
        let e = entry("", [0; 32]);
        plant_in(&c, reg, e.clone());
        let p = bs58::encode(P).into_string();
        let args = json!({"program": p});
        let get = |m: &str| dispatch(&c, None, &cfg, m, &args).unwrap();
        let outcome = |verdict, reason, rebuilt: Option<[u8; 32]>| Outcome {
            verdict,
            reason,
            rebuilt_image_id: rebuilt,
            elf: false,
        };
        let img = hex::encode(e.image_id);
        let result = |verdict: &str, at: u64, rebuilt: Value, reason: Value, text: Value| {
            json!({"verdict": verdict, "at_ms": at, "image_id": img, "commit": "abc", "builder": "b",
                   "rebuilt_image_id": rebuilt, "elf": false, "reason": reason, "reason_text": text})
        };
        let rebuilt = hex::encode([4u8; 32]);
        let check = |verdict: &str, verified: bool, local: Value| {
            let r = get("resolveProgram");
            assert_eq!(r["label"]["verdict"], verdict, "{r}");
            assert_eq!(r["label"]["verified"], verified, "{r}");
            assert_eq!(r["local_result"], local, "{r}");
            let m = get("localMark");
            let mark = if verified {
                json!({"image_id": img, "commit": "abc", "builder": "b", "at_ms": 5})
            } else {
                Value::Null
            };
            assert_eq!(
                m,
                json!({"mark": mark, "verdict": verdict, "result": local}),
                "{m}"
            );
        };

        check("unverified", false, Value::Null);

        let su = outcome(T::SourceUnavailable, Some(Reason::NoStorageNode), None);
        set_result(&cfg, &e, &su, 1).unwrap().unwrap();
        check(
            "source-unavailable",
            false,
            result(
                "source-unavailable",
                1,
                Value::Null,
                json!("no-storage-node"),
                json!(Reason::NoStorageNode.text()),
            ),
        );

        set_result(&cfg, &e, &outcome(T::BuildFailed, None, None), 2)
            .unwrap()
            .unwrap();
        check(
            "build-failed",
            false,
            result("build-failed", 2, Value::Null, Value::Null, Value::Null),
        );

        let mm = outcome(T::Mismatch, Some(Reason::ImageIdDiffers), Some([4; 32]));
        set_result(&cfg, &e, &mm, 3).unwrap().unwrap();
        check(
            "mismatch",
            false,
            result(
                "mismatch",
                3,
                json!(rebuilt),
                json!("image-id-differs"),
                json!(Reason::ImageIdDiffers.text()),
            ),
        );

        set_result(&cfg, &e, &Outcome::matched(Some([2; 32])), 5)
            .unwrap()
            .unwrap();
        let ok = result(
            "match",
            5,
            json!(hex::encode([2u8; 32])),
            Value::Null,
            Value::Null,
        );
        check("match", true, ok.clone());
        for k in NINE {
            assert!(ok.get(k).is_some(), "{k}");
        }
        assert_eq!(
            get("resolveProgram")["local_result"]
                .as_object()
                .unwrap()
                .len(),
            9
        );

        // The chain moves on: the match record is about an image the loader no longer runs.
        c.set_state(
            P,
            LOADER_ID,
            [&[0u8][..], &[3; 32], &[1; 32], &[1]].concat(),
        );
        let r = get("resolveProgram");
        assert_eq!(r["freshness"], "stale");
        check("stale", false, Value::Null);
    }

    /// Two registered programs: `P` ("counter", seq 0) and `Q` ("other", seq 1), headers agreeing.
    fn plant_two(c: &MemChain, reg: Id) -> (Entry, Entry) {
        const Q: Id = [8; 32];
        let p = entry("", [0; 32]);
        plant_in(c, reg, p.clone());
        let mut q = entry("", [0; 32]);
        q.program = AccountId(Q);
        q.name = "other".into();
        q.seq = 1;
        q.prev_global = Some(AccountId(P));
        let acct = AccountRecord {
            layout: LAYOUT,
            canonical: Some(q.clone()),
            tp_head: None,
            tp_count: 0,
            author_head: None,
            author_count: 0,
        };
        c.set_state(Q, reg, encode_record(&State::Account(acct)));
        c.set_state(
            Q,
            LOADER_ID,
            [&[0u8][..], &[2; 32], &[1; 32], &[1]].concat(),
        );
        let root = Root {
            layout: LAYOUT,
            head: Some(AccountId(Q)),
            count: 2,
        };
        c.set_state(
            root_addr(&AccountId(reg)).0,
            reg,
            encode_record(&State::Root(root)),
        );
        (p, q)
    }

    #[test]
    fn list_and_search_rows_carry_the_verdict() {
        use registry_sdk::marks::{Outcome, Reason, TrustState as T, set_result};
        env();
        let reg: Id = [0x79; 32];
        let cfg = Config {
            registry_id: reg,
            ..Config::default()
        };
        let c = MemChain::default();
        let (p, q) = plant_two(&c, reg);
        set_result(&cfg, &p, &Outcome::matched(Some([2; 32])), 5)
            .unwrap()
            .unwrap();
        let mm = Outcome {
            verdict: T::Mismatch,
            reason: Some(Reason::ImageIdDiffers),
            rebuilt_image_id: Some([4; 32]),
            elf: false,
        };
        set_result(&cfg, &q, &mm, 6).unwrap().unwrap();
        let verdicts = |m: &str, args: Value| {
            let r = dispatch(&c, None, &cfg, m, &args).unwrap();
            assert_eq!(r["source"], "live", "{r}");
            r["entries"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| {
                    (
                        e["name"].as_str().unwrap().to_string(),
                        e["version"].as_str().unwrap().to_string(),
                        e["verdict"].clone(),
                    )
                })
                .collect::<Vec<_>>()
        };
        let by = |mut v: Vec<(String, String, Value)>| {
            v.sort_by(|a, b| a.0.cmp(&b.0));
            v
        };
        let want = vec![
            ("counter".to_string(), "1.0.0".to_string(), json!("match")),
            ("other".to_string(), "1.0.0".to_string(), json!("mismatch")),
        ];
        assert_eq!(by(verdicts("listEntries", json!({}))), want);
        // searchEntries rows carry the key too
        assert_eq!(
            verdicts("searchEntries", json!({"name": "other"})),
            vec![want[1].clone()]
        );
        assert_eq!(verdicts("searchEntries", json!({"tag": "demo"})).len(), 2);

        // The author updates P on chain: new version, new image id (header too), revision + 1. Root is untouched.
        let mut p2 = p.clone();
        p2.version = "2.0.0".into();
        p2.image_id = [9; 32];
        p2.revision = 1;
        let acct = AccountRecord {
            layout: LAYOUT,
            canonical: Some(p2),
            tp_head: None,
            tp_count: 0,
            author_head: None,
            author_count: 0,
        };
        c.set_state(P, reg, encode_record(&State::Account(acct)));
        c.set_state(
            P,
            LOADER_ID,
            [&[0u8][..], &[9; 32], &[1; 32], &[1]].concat(),
        );
        let got = by(verdicts("listEntries", json!({})));
        assert_eq!(
            got[0],
            (
                "counter".to_string(),
                "2.0.0".to_string(),
                json!("unverified")
            )
        );
        assert_eq!(got[1], want[1]);
    }

    #[test]
    fn search_entries_honours_full() {
        env();
        let reg: Id = [0x7a; 32];
        let cfg = Config {
            registry_id: reg,
            ..Config::default()
        };
        let c = MemChain::default();
        let (p, _) = plant_two(&c, reg);
        let name = |args: Value| {
            let r = dispatch(&c, None, &cfg, "searchEntries", &args).unwrap();
            r["entries"][0]["version"].clone()
        };
        let q = json!({"name": "counter"});
        assert_eq!(name(q.clone()), "1.0.0");
        // The author updates P on chain; no result is on file, so only a full read sees it.
        let mut p2 = p.clone();
        p2.version = "2.0.0".into();
        p2.revision = 1;
        let acct = AccountRecord {
            layout: LAYOUT,
            canonical: Some(p2),
            tp_head: None,
            tp_count: 0,
            author_head: None,
            author_count: 0,
        };
        c.set_state(P, reg, encode_record(&State::Account(acct)));
        assert_eq!(name(q.clone()), "1.0.0");
        assert_eq!(name(json!({"name": "counter", "full": true})), "2.0.0");
    }

    #[test]
    fn a_row_without_a_verdict_has_no_key() {
        let row = |verdict| Row {
            entry: entry("", [0; 32]),
            no_program: false,
            verdict,
        };
        let r = rows_json(
            &[row(Some(TrustState::Match)), row(None)],
            Source::Cache { age_secs: 3 },
        );
        assert_eq!(r["entries"][0]["verdict"], "match");
        assert!(
            r["entries"][1]
                .as_object()
                .unwrap()
                .get("verdict")
                .is_none()
        );
        assert_eq!(r["entries"][1]["no_program"], false);
        assert_eq!(r["source"], json!({"cache_age_secs": 3}));
    }

    #[test]
    fn local_mark_with_author_reads_the_third_party_entry() {
        use registry_core::entry_addr;
        use registry_sdk::marks::{Outcome, Reason, TrustState as T, set_result};
        env();
        let reg: Id = [0x78; 32];
        let cfg = Config {
            registry_id: reg,
            ..Config::default()
        };
        let c = MemChain::default();
        let mut e = entry("", [0; 32]);
        e.kind = Kind::ThirdParty;
        let addr = entry_addr(
            &AccountId(reg),
            Kind::ThirdParty,
            &AccountId(P),
            &AccountId(A),
        );
        c.set_state(addr.0, reg, encode_record(&State::ThirdParty(e.clone())));
        c.set_state(
            P,
            LOADER_ID,
            [&[0u8][..], &[2; 32], &[1; 32], &[1]].concat(),
        );
        let args = json!({"program": bs58::encode(P).into_string(), "author": bs58::encode(A).into_string()});
        let local = || dispatch(&c, None, &cfg, "localMark", &args).unwrap();
        assert_eq!(
            local(),
            json!({"mark": null, "verdict": "unverified", "result": null})
        );
        let mm = Outcome {
            verdict: T::Mismatch,
            reason: Some(Reason::ElfDiffers),
            rebuilt_image_id: Some([2; 32]),
            elf: true,
        };
        set_result(&cfg, &e, &mm, 7).unwrap().unwrap();
        let r = local();
        assert_eq!(
            (r["mark"].clone(), r["verdict"].clone()),
            (Value::Null, json!("mismatch"))
        );
        assert_eq!(r["result"]["reason"], "elf-differs");
        assert_eq!(r["result"].as_object().unwrap().len(), 9);
        // no such entry: unverified, no cache fallback
        let none = json!({"program": bs58::encode(P).into_string(), "author": bs58::encode([1u8; 32]).into_string()});
        assert_eq!(
            dispatch(&c, None, &cfg, "localMark", &none).unwrap(),
            json!({"mark": null, "verdict": "unverified", "result": null})
        );
    }

    #[test]
    fn bad_arguments_are_errors_not_panics() {
        env();
        let c = MemChain::default();
        assert!(
            run(&c, None, "resolveProgram", json!({}))["error"]
                .as_str()
                .unwrap()
                .contains("missing `program`")
        );
        assert!(
            run(&c, None, "resolveProgram", json!({"program": "xyz"}))["error"]
                .as_str()
                .unwrap()
                .contains("base58")
        );
        assert!(
            run(&c, None, "searchEntries", json!({}))["error"]
                .as_str()
                .unwrap()
                .contains("give name")
        );
        assert!(
            run(&c, None, "searchEntries", json!({"name": 3}))["error"]
                .as_str()
                .unwrap()
                .contains("string")
        );
        // an unregistered program resolves to "not registered", it does not fail
        let r = run(
            &c,
            None,
            "resolveProgram",
            json!({"program": bs58::encode(P).into_string()}),
        );
        assert_eq!(
            (r["registered"].clone(), r["freshness"].clone()),
            (json!(false), json!("no-program"))
        );
        // a mark needs a fresh entry
        assert!(
            run(
                &c,
                None,
                "setLocalMark",
                json!({"program": bs58::encode(P).into_string()})
            )["error"]
                .as_str()
                .unwrap()
                .contains("no fresh entry")
        );
    }

    #[test]
    fn config_round_trips_and_refuses_unknown_keys() {
        env();
        let r: Value = serde_json::from_str(&call("getConfig", "")).unwrap();
        assert!(r["config"]["sequencer_url"].is_string());
        let out = call(
            "setConfig",
            r#"{"sequencer_url":"http://127.0.0.1:1","allow_git":true}"#,
        );
        let r: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(
            (
                r["config"]["sequencer_url"].clone(),
                r["config"]["allow_git"].clone()
            ),
            (json!("http://127.0.0.1:1"), json!(true))
        );
        let r: Value = serde_json::from_str(&call("getConfig", "{}")).unwrap();
        assert_eq!(r["config"]["sequencer_url"], "http://127.0.0.1:1");
        assert!(call("setConfig", r#"{"nope":1}"#).starts_with("error: unknown key `nope`"));
        assert!(call("setConfig", r#"{"registry_id":"bad"}"#).starts_with("error: "));
        // chain methods go through the config above: nothing listens on port 1
        let out = call(
            "resolveProgram",
            &json!({"program": bs58::encode(P).into_string()}).to_string(),
        );
        assert!(out.starts_with("error: "), "{out}");
    }

    #[test]
    fn a_panic_becomes_an_error_string() {
        assert_eq!(guarded(|| panic!("boom")), "error: internal");
        assert_eq!(guarded(|| "ok".into()), "ok");
    }

    #[test]
    fn bad_method_and_bad_json() {
        env();
        assert_eq!(call("nope", "{}"), "error: unknown method `nope`");
        assert!(call("getConfig", "[1]").starts_with("error: arguments must be a JSON object"));
        assert!(call("getConfig", "{").starts_with("error: bad JSON"));
    }

    // ---- getListing ----

    use registry_sdk::storage::BlobError;
    use sha2::{Digest, Sha256};
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use std::time::Duration;

    fn sha_of(b: &[u8]) -> [u8; 32] {
        Sha256::digest(b).into()
    }

    /// A PNG the way an author might make it: `side` square, RGBA, a gradient.
    fn icon_png(side: u32) -> Vec<u8> {
        let mut px = Vec::new();
        for y in 0..side {
            for x in 0..side {
                px.extend_from_slice(&[x as u8, y as u8, ((x + y) / 2) as u8, 255]);
            }
        }
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, side, side);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        let mut w = e.write_header().unwrap();
        w.write_image_data(&px).unwrap();
        w.finish().unwrap();
        out
    }

    /// Publish a listing with the given icon bytes; return its pointer. `tag` keeps listings apart.
    fn listing(m: &MemBlobs, tag: &str, icon: Option<&[u8]>) -> (String, [u8; 32]) {
        let icon = icon.map(|b| {
            json!({"cid": m.put(b).unwrap(), "sha256": hex::encode(sha_of(b)), "type": "image/png"})
        });
        let mut v = json!({"v": 1, "description": format!("About {tag}"),
            "links": [{"label": "Docs", "url": "https://example.org:8443/docs"}],
            "screenshots": [{"cid": "cidshot", "sha256": hex::encode([1u8; 32]), "type": "image/png", "caption": "Main"}]});
        if let Some(i) = icon {
            v["icon"] = i;
        }
        let bytes = serde_json::to_vec(&v).unwrap();
        (m.put(&bytes).unwrap(), sha_of(&bytes))
    }

    fn ask(g: &Gate, b: Option<&dyn Blobs>, cid: &str, sha: [u8; 32], size: Option<u32>) -> Value {
        let mut a = json!({"cid": cid, "sha256": hex::encode(sha)});
        if let Some(s) = size {
            a["size"] = s.into();
        }
        get_listing(g, b, &a).unwrap_or_else(|e| json!({"error": e}))["listing"].clone()
    }

    #[test]
    fn base64_matches_the_standard_vectors() {
        for (i, o) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(b64(i.as_bytes()), o);
        }
        assert_eq!(b64(&[0xfb, 0xff, 0xbe]), "+/++");
    }

    #[test]
    fn get_listing_returns_scaled_pixels_and_text() {
        env();
        let m = MemBlobs::default();
        let png = icon_png(256);
        let (cid, sha) = listing(&m, "happy", Some(&png));
        let g = Gate::default();
        let mut sizes = vec![];
        for (ask_size, side) in [
            (None, 128u32),
            (Some(128), 128),
            (Some(64), 64),
            (Some(32), 32),
        ] {
            let r = ask(&g, Some(&m), &cid, sha, ask_size);
            assert_eq!(
                (r["status"].clone(), r["icon_status"].clone()),
                (json!("available"), json!("ok")),
                "{r}"
            );
            assert_eq!(
                (r["reason"].clone(), r["icon_reason"].clone()),
                (Value::Null, Value::Null)
            );
            assert_eq!(
                (r["icon"]["w"].clone(), r["icon"]["h"].clone()),
                (json!(side), json!(side))
            );
            let want = icon_rgba(&png, side).unwrap();
            assert_eq!(r["icon"]["rgba"], json!(b64(&want.pixels)));
            assert_eq!(
                r["icon"]["rgba"].as_str().unwrap().len(),
                (side * side * 4).div_ceil(3) as usize * 4
            );
            assert_eq!(r["description"], "About happy");
            assert_eq!(
                r["links"],
                json!([{"label": "Docs", "url": "https://example.org:8443/docs", "host": "example.org"}])
            );
            assert_eq!(r["screenshots"][0]["caption"], "Main");
            assert!(r.get("rgba").is_none());
            sizes.push(json!({"listing": r}).to_string().len());
        }
        eprintln!("reply bytes at 128/128/64/32: {sizes:?}");
        // 256 -> 128 is an exact 2x2 box: pixel 0 averages (0,0) (1,0) (0,1) (1,1)
        assert_eq!(&icon_rgba(&png, 128).unwrap().pixels[..4], [1, 1, 0, 255]);
        // the first call wrote the cache file, so the later ones say cached
        assert_eq!(ask(&g, Some(&m), &cid, sha, Some(64))["cached"], true);
        assert!(cached_icon(&sha).is_some());
        // never upscaled: a 64 px source asked for 128 stays 64
        let (c2, s2) = listing(&m, "small", Some(&icon_png(64)));
        assert_eq!(ask(&g, Some(&m), &c2, s2, None)["icon"]["w"], 64);
        // `cached` is false the first time
        let (c3, s3) = listing(&m, "first", Some(&icon_png(64)));
        assert_eq!(ask(&g, Some(&m), &c3, s3, Some(32))["cached"], false);
    }

    #[test]
    fn get_listing_refuses_other_sizes_and_bad_pointers() {
        env();
        let g = Gate::default();
        for bad in [
            json!(0),
            json!(16),
            json!(48),
            json!(256),
            json!("64"),
            json!(64.5),
            json!(-32),
            json!(true),
        ] {
            let e = get_listing(&g, None, &json!({"cid": "", "size": bad})).unwrap_err();
            assert_eq!(e, "`size` must be 32, 64 or 128", "{bad}");
        }
        assert!(
            get_listing(&g, None, &json!({"cid": "x", "sha256": "zz"}))
                .unwrap_err()
                .contains("sha256")
        );
        assert!(
            get_listing(&g, None, &json!({"cid": "x"}))
                .unwrap_err()
                .contains("sha256")
        );
        assert!(
            get_listing(&g, None, &json!({"cid": 5}))
                .unwrap_err()
                .contains("string")
        );
    }

    #[test]
    fn get_listing_failures_are_fixed_status_words() {
        env();
        let g = Gate::default();
        let m = MemBlobs::default();
        let (cid, sha) = listing(&m, "mismatch", None);
        // wrong hash: the file is not shown
        let r = ask(&g, Some(&m), &cid, [9; 32], None);
        assert_eq!(r["status"], "hash-mismatch");
        assert_eq!(
            r["reason"],
            "The listing file does not match the hash on chain. It is not shown."
        );
        assert_eq!(
            (r["icon"].clone(), r["description"].clone()),
            (Value::Null, Value::Null)
        );
        // missing
        let r = ask(&g, Some(&m), "nope-cid", [8; 32], None);
        assert_eq!(
            (r["status"].clone(), r["reason"].clone()),
            (
                json!("not-found"),
                json!("The listing file was not found on storage.")
            )
        );
        // storage down (no client)
        let r = ask(&g, None, "gone-cid", [7; 32], None);
        assert_eq!(r["status"], "storage-unavailable");
        assert_eq!(
            r["reason"],
            "The listing file is not available from storage now."
        );
        // the same listing works when the right hash is given
        assert_eq!(ask(&g, Some(&m), &cid, sha, None)["status"], "available");
        // not a manifest: invalid
        let junk = b"{\"v\": 2}";
        let (jc, js) = (m.put(junk).unwrap(), sha_of(junk));
        assert_eq!(ask(&g, Some(&m), &jc, js, None)["status"], "invalid");
    }

    #[test]
    fn get_listing_icon_failure_keeps_the_text() {
        env();
        let g = Gate::default();
        let m = MemBlobs::default();
        // right hash, but not a PNG
        let (cid, sha) = listing(&m, "badicon", Some(b"not a png at all"));
        let r = ask(&g, Some(&m), &cid, sha, None);
        assert_eq!(
            (r["status"].clone(), r["icon_status"].clone()),
            (json!("available"), json!("invalid"))
        );
        assert_eq!(
            r["icon_reason"],
            "The icon is not shown: it is not a picture this version reads."
        );
        assert_eq!(
            (r["icon"].clone(), r["description"].clone()),
            (Value::Null, json!("About badicon"))
        );
        assert_eq!(r["links"].as_array().unwrap().len(), 1);
        assert!(cached_icon(&sha).is_none());
        // icon named but not on storage
        let gone = json!({"v": 1, "description": "gone", "icon": {"cid": "no-such", "sha256": hex::encode([3u8; 32]), "type": "image/png"}});
        let b = serde_json::to_vec(&gone).unwrap();
        let (c2, s2) = (m.put(&b).unwrap(), sha_of(&b));
        let r = ask(&g, Some(&m), &c2, s2, None);
        assert_eq!(
            (r["status"].clone(), r["icon_status"].clone()),
            (json!("available"), json!("not-found"))
        );
        assert_eq!(r["description"], "gone");
        // an icon of the wrong size is invalid too
        let (c3, s3) = listing(&m, "wrongsize", Some(&icon_png(63)));
        assert_eq!(ask(&g, Some(&m), &c3, s3, None)["icon_status"], "invalid");
        // no icon in the manifest: status none for the icon, text still there
        let (c4, s4) = listing(&m, "noicon", None);
        let r = ask(&g, Some(&m), &c4, s4, None);
        assert_eq!(
            (
                r["icon_status"].clone(),
                r["icon_reason"].clone(),
                r["description"].clone()
            ),
            (json!("none"), Value::Null, json!("About noicon"))
        );
    }

    #[test]
    fn get_listing_with_no_pointer_is_none_and_does_no_io() {
        env();
        let g = Gate::default();
        for a in [
            json!({}),
            json!({"cid": ""}),
            json!({"cid": "", "sha256": ""}),
            json!({"cid": null, "size": 64}),
        ] {
            let r = get_listing(&g, None, &a).unwrap()["listing"].clone();
            assert_eq!(
                (
                    r["status"].clone(),
                    r["icon"].clone(),
                    r["icon_status"].clone()
                ),
                (json!("none"), Value::Null, json!("none")),
                "{a}"
            );
            assert_eq!(
                (
                    r["links"].clone(),
                    r["screenshots"].clone(),
                    r["cached"].clone()
                ),
                (json!([]), json!([]), json!(false))
            );
        }
        // through the public entry point too, with no chain and no config
        let out = call("getListing", r#"{"cid":""}"#);
        assert_eq!(
            serde_json::from_str::<Value>(&out).unwrap()["listing"]["status"],
            "none"
        );
    }

    /// Counts calls to `get`; fails them all, or answers after a pause.
    #[derive(Default)]
    struct Probe {
        gets: AtomicUsize,
        active: AtomicUsize,
        most: AtomicUsize,
        pause: Duration,
    }
    impl Blobs for Probe {
        fn put(&self, _: &[u8]) -> Result<registry_sdk::storage::Cid, BlobError> {
            Err(BlobError::NotConfigured)
        }
        fn get(&self, _: &str, _: usize, _: Duration) -> Result<Vec<u8>, BlobError> {
            self.gets.fetch_add(1, SeqCst);
            let now = self.active.fetch_add(1, SeqCst) + 1;
            self.most.fetch_max(now, SeqCst);
            std::thread::sleep(self.pause);
            self.active.fetch_sub(1, SeqCst);
            Err(BlobError::Unresolvable("storage down".into()))
        }
        fn pin(&self, _: &str) -> Result<(), BlobError> {
            Ok(())
        }
    }

    #[test]
    fn get_listing_stops_after_two_failures_for_a_pointer() {
        env();
        let g = Gate::default();
        let p = Probe::default();
        let first = ask(&g, Some(&p), "dead-1", [5; 32], None);
        assert_eq!(first["status"], "storage-unavailable");
        for _ in 0..4 {
            assert_eq!(ask(&g, Some(&p), "dead-1", [5; 32], None), first);
        }
        // two storage calls, then the memory answers (also for another size)
        assert_eq!(p.gets.load(SeqCst), 2);
        assert_eq!(ask(&g, Some(&p), "dead-1", [5; 32], Some(32)), first);
        assert_eq!(p.gets.load(SeqCst), 2);
        // another pointer has its own two tries
        ask(&g, Some(&p), "dead-2", [6; 32], None);
        assert_eq!(p.gets.load(SeqCst), 3);
        // a new config clears the memory
        g.clear();
        ask(&g, Some(&p), "dead-1", [5; 32], None);
        assert_eq!(p.gets.load(SeqCst), 4);
        // a success forgets earlier failures: the pointer works once storage is back
        let m = MemBlobs::default();
        let (cid, sha) = listing(&m, "later", None);
        ask(&g, Some(&p), &cid, sha, None);
        assert_eq!(ask(&g, Some(&m), &cid, sha, None)["status"], "available");
        assert_eq!(ask(&g, Some(&p), &cid, sha, None)["status"], "available");
    }

    #[test]
    fn get_listing_runs_one_fetch_at_a_time() {
        env();
        let g = Gate::default();
        let p = Probe {
            pause: Duration::from_millis(40),
            ..Probe::default()
        };
        std::thread::scope(|s| {
            for i in 0..4u8 {
                let (g, p) = (&g, &p);
                s.spawn(move || ask(g, Some(p), &format!("slow-{i}"), [i; 32], None));
            }
        });
        assert_eq!((p.gets.load(SeqCst), p.most.load(SeqCst)), (4, 1));
    }

    #[test]
    fn rows_and_resolve_carry_the_pointer_and_never_fetch() {
        env();
        let reg: Id = [0x7b; 32];
        let cfg = Config {
            registry_id: reg,
            ..Config::default()
        };
        let m = MemBlobs::default();
        let (lcid, lsha) = listing(&m, "rows", Some(&icon_png(64)));
        let mut e = entry("", [0; 32]);
        e.listing_cid = lcid.clone();
        e.listing_sha256 = lsha;
        let c = MemChain::default();
        plant_in(&c, reg, e);
        let p = bs58::encode(P).into_string();
        let a = bs58::encode(A).into_string();
        let probe = Probe::default();
        let get =
            |method: &str, args: Value| dispatch(&c, Some(&probe), &cfg, method, &args).unwrap();
        let rows = |v: &Value| v["entries"][0].clone();
        let all = [
            rows(&get("listEntries", json!({}))),
            rows(&get("searchEntries", json!({"name": "counter"}))),
            get("resolveProgram", json!({"program": p}))["entry"].clone(),
            rows(&get("entriesByAuthor", json!({"author": a}))),
        ];
        for r in &all {
            assert_eq!(r["listing_cid"], json!(lcid), "{r}");
            assert_eq!(r["listing_sha256"], json!(hex::encode(lsha)));
            assert_eq!(r["icon_cached"], false, "no fetch, so not cached yet");
            assert!(r.get("icon").is_none());
        }
        assert_eq!(probe.gets.load(SeqCst), 0, "list calls never touch storage");
        // fetch once through getListing, and every row now knows the icon is on disk
        let g = Gate::default();
        assert_eq!(ask(&g, Some(&m), &lcid, lsha, None)["icon_status"], "ok");
        assert_eq!(rows(&get("listEntries", json!({})))["icon_cached"], true);
        assert_eq!(
            get("resolveProgram", json!({"program": p}))["entry"]["icon_cached"],
            true
        );
        assert_eq!(probe.gets.load(SeqCst), 0);
        // an entry with no listing: empty strings, no icon
        let plain = entry("", [0; 32]);
        let r = entry_json(&plain);
        assert_eq!(
            (
                r["listing_cid"].clone(),
                r["listing_sha256"].clone(),
                r["icon_cached"].clone()
            ),
            (json!(""), json!(""), json!(false))
        );
    }

    #[test]
    fn third_party_entries_carry_the_pointer() {
        use registry_core::entry_addr;
        env();
        let reg: Id = [0x7c; 32];
        let cfg = Config {
            registry_id: reg,
            ..Config::default()
        };
        let c = MemChain::default();
        let mut e = entry("", [0; 32]);
        e.kind = Kind::ThirdParty;
        e.listing_cid = "third-cid".into();
        e.listing_sha256 = [4; 32];
        let addr = entry_addr(
            &AccountId(reg),
            Kind::ThirdParty,
            &AccountId(P),
            &AccountId(A),
        );
        c.set_state(addr.0, reg, encode_record(&State::ThirdParty(e.clone())));
        let acct = AccountRecord {
            layout: LAYOUT,
            canonical: None,
            tp_head: Some(AccountId(addr.0)),
            tp_count: 1,
            author_head: None,
            author_count: 0,
        };
        c.set_state(P, reg, encode_record(&State::Account(acct)));
        let r = dispatch(
            &c,
            None,
            &cfg,
            "thirdPartyEntries",
            &json!({"program": bs58::encode(P).into_string()}),
        )
        .unwrap();
        assert_eq!(r["count"], 1, "{r}");
        assert_eq!(r["entries"][0]["listing_cid"], "third-cid");
        assert_eq!(
            r["entries"][0]["listing_sha256"],
            json!(hex::encode([4u8; 32]))
        );
    }

    #[test]
    fn eleven_methods() {
        assert_eq!(METHODS.len(), 11);
        assert!(METHODS.contains(&"getListing"));
    }
}
