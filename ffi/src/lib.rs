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
    Blobs, Chain, Config, CtlBlobs, Freshness, IdlStatus, Mark, Query, Resolved, Row, RpcChain,
    Source, TrustState, by_author, find_entry, freshness_name, kind_name, local_result,
    resolve_or_cache, result_for, result_json, rows, set_mark, third_party, trust_state,
};
use serde_json::{Map, Value, json};
use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;
use std::time::{SystemTime, UNIX_EPOCH};

/// Every method name `lpr_call` accepts.
pub const METHODS: [&str; 10] = [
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
        "idl_cid": e.idl_cid, "idl_sha256": hex::encode(e.idl_sha256), "source_url": e.source_url, "source_commit": e.source_commit,
        "source_cid": e.source_cid, "source_sha256": e.source_sha256.map(hex::encode),
        "build": {"builder": e.build.builder, "manifest_path": e.build.manifest_path, "bin": e.build.bin, "features": e.build.features, "locked": e.build.locked},
        "registered_at_ms": e.registered_at_ms, "updated_at_ms": e.updated_at_ms, "revision": e.revision, "seq": e.seq,
    })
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
}
