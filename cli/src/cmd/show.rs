//! `show`: one program, live from the chain (cache with its age when the sequencer is down).

use super::{id_arg, kind_name, load_config, source_json, source_text};
use crate::Network;
use clap::Args;
use registry_sdk::{
    CtlBlobs, Freshness, IdlStatus, Mark, RpcChain, TrustState, resolve_or_cache, result_for,
    result_json, trust_state,
};
use serde_json::json;
use std::process::ExitCode;

#[derive(Args)]
pub struct Cmd {
    /// Program account (base58)
    program: String,
}

fn freshness(f: Option<Freshness>) -> &'static str {
    match f {
        Some(Freshness::Fresh) => "fresh",
        Some(Freshness::Stale) => "stale (loader image differs from the entry)",
        Some(Freshness::NotAProgram) => "no program at this account",
        None => "unknown",
    }
}

/// (short status word, reason when not available)
fn idl_status(s: &IdlStatus) -> (&'static str, String) {
    match s {
        IdlStatus::Available(_) => ("available", String::new()),
        IdlStatus::Unresolvable(r) => ("unresolvable", r.clone()),
        IdlStatus::HashMismatch => (
            "hash-mismatch",
            "content does not match the on-chain SHA-256".into(),
        ),
        IdlStatus::ParseError(r) => ("parse-error", r.clone()),
        IdlStatus::NotConfigured => ("not-configured", "no storage client configured".into()),
    }
}

/// For the JSON reply: the match-only `local_mark` (as before), the six-state `verdict` name and
/// the full `local_result` (`null` when no record counts).
fn local_json(
    freshness: Option<Freshness>,
    result: Option<&Mark>,
) -> (serde_json::Value, &'static str, serde_json::Value) {
    let mark = result
        .filter(|m| m.verdict == TrustState::Match)
        .map(|m| json!({"commit": m.commit, "builder": m.builder, "at_ms": m.at_ms}));
    let verdict = trust_state(freshness, result).name();
    (json!(mark), verdict, json!(result.map(result_json)))
}

pub fn run(c: Cmd, network: Network, as_json: bool) -> Result<ExitCode, String> {
    let cfg = load_config(network)?;
    let program = id_arg(&c.program)?;
    let chain = RpcChain::new(&cfg.sequencer_url).map_err(|e| e.to_string())?;
    let blobs = CtlBlobs::new(&cfg);
    let (r, src) =
        resolve_or_cache(&chain, Some(&blobs), &cfg, program).map_err(|e| e.to_string())?;
    let (src_text, src_json) = (source_text(src), source_json(src));
    let Some(e) = &r.entry else {
        let why = r
            .unsupported_layout
            .map_or("not registered".to_string(), registry_sdk::layout_reason);
        if as_json {
            println!(
                "{}",
                json!({"program": c.program, "registered": false, "reason": why, "freshness": freshness(r.freshness), "source": src_json})
            );
        } else {
            println!("{}: {why} (source: {src_text})", c.program);
        }
        return Ok(ExitCode::from(1));
    };
    // A record only counts while the entry's image is the live one (`result_for` checks it).
    let result = result_for(&cfg, &r).map_err(|e| e.to_string())?;
    let (mark, verdict, local_result) = local_json(r.freshness, result.as_ref());
    let (idl, idl_reason) = idl_status(&r.idl);
    if as_json {
        println!(
            "{}",
            json!({
                "program": c.program, "registered": true, "name": e.name, "version": e.version, "kind": kind_name(e.kind),
                "author": bs58::encode(e.author.0).into_string(), "author_label": e.author_label, "description": e.description,
                "tags": e.tags, "freshness": freshness(r.freshness), "idl": {"status": idl, "reason": idl_reason},
                "third_party_count": r.third_party_count, "local_mark": mark, "verdict": verdict, "local_result": local_result,
                "listing": (!e.listing_cid.is_empty()).then(|| json!({"cid": e.listing_cid, "sha256": hex::encode(e.listing_sha256)})),
                "revision": e.revision, "seq": e.seq, "source": src_json,
            })
        );
    } else {
        println!("{} {} ({})", e.name, e.version, kind_name(e.kind));
        println!("program      {}", c.program);
        println!(
            "author       {} ({})",
            e.author_label,
            bs58::encode(e.author.0).into_string()
        );
        println!("description  {}", e.description);
        if !e.tags.is_empty() {
            println!("tags         {}", e.tags.join(", "));
        }
        println!("freshness    {}", freshness(r.freshness));
        println!(
            "idl          {idl}{}",
            if idl_reason.is_empty() {
                String::new()
            } else {
                format!(" ({idl_reason})")
            }
        );
        // The pointer only. `listing get` fetches and checks it.
        if e.listing_cid.is_empty() {
            println!("listing      none");
        } else {
            println!(
                "listing      {} (sha256 {})",
                e.listing_cid,
                hex::encode(e.listing_sha256)
            );
        }
        println!("third-party  {}", r.third_party_count);
        match result.as_ref().filter(|m| m.verdict == TrustState::Match) {
            Some(m) => println!(
                "local mark   verified at commit {} (builder {})",
                m.commit, m.builder
            ),
            None => println!("local mark   none"),
        }
        println!("verdict      {verdict}");
        if let Some(why) = result.as_ref().and_then(|m| m.reason) {
            println!("reason       {}", why.text());
        }
        println!("source       {src_text}");
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use registry_sdk::Reason;

    fn mark(verdict: &str, reason: Option<&str>) -> Mark {
        serde_json::from_value(json!({
            "image_id": "", "commit": "abc", "builder": "b", "at_ms": 7, "claim": "", "verdict": verdict, "reason": reason,
        }))
        .unwrap()
    }

    #[test]
    fn local_json_keeps_local_mark_match_only_and_adds_verdict_and_result() {
        let fresh = Some(Freshness::Fresh);
        let (lm, v, lr) = local_json(fresh, None);
        assert!(lm.is_null() && lr.is_null() && v == "unverified");
        let (lm, v, lr) = local_json(fresh, Some(&mark("match", None)));
        assert_eq!((lm["commit"].as_str(), v), (Some("abc"), "match"));
        assert_eq!(lr["verdict"], "match");
        let m = mark("mismatch", Some("image-id-differs"));
        let (lm, v, lr) = local_json(fresh, Some(&m));
        assert!(lm.is_null(), "a failure is never a local mark");
        assert_eq!(
            (v, lr["reason"].as_str()),
            ("mismatch", Some("image-id-differs"))
        );
        assert_eq!(lr["reason_text"], Reason::ImageIdDiffers.text());
        // a stale header outranks the record; the record is not shown as a result
        let (_, v, _) = local_json(Some(Freshness::Stale), None);
        assert_eq!(v, "stale");
    }
}
