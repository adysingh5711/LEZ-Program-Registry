//! `show`: one program, live from the chain (cache with its age when the sequencer is down).

use super::{id_arg, kind_name, load_config, source_json, source_text};
use crate::Network;
use clap::Args;
use registry_sdk::{CtlBlobs, Freshness, IdlStatus, RpcChain, local_mark, resolve_or_cache};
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
            .map_or("not registered".to_string(), |n| {
                format!("record layout {n} is newer than this client")
            });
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
    // A mark only counts while the entry's image is the live one.
    let mark = if r.freshness == Some(Freshness::Fresh) {
        local_mark(&cfg, e, e.image_id).map_err(|e| e.to_string())?
    } else {
        None
    };
    let (idl, idl_reason) = idl_status(&r.idl);
    if as_json {
        println!(
            "{}",
            json!({
                "program": c.program, "registered": true, "name": e.name, "version": e.version, "kind": kind_name(e.kind),
                "author": bs58::encode(e.author.0).into_string(), "author_label": e.author_label, "description": e.description,
                "tags": e.tags, "freshness": freshness(r.freshness), "idl": {"status": idl, "reason": idl_reason},
                "third_party_count": r.third_party_count, "local_mark": mark.map(|m| json!({"commit": m.commit, "builder": m.builder, "at_ms": m.at_ms})),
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
        println!("third-party  {}", r.third_party_count);
        match mark {
            Some(m) => println!(
                "local mark   verified at commit {} (builder {})",
                m.commit, m.builder
            ),
            None => println!("local mark   none"),
        }
        println!("source       {src_text}");
    }
    Ok(ExitCode::SUCCESS)
}
