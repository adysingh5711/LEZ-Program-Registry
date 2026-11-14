//! `pin`: ask your storage node to keep the IDL and source archive of one program or of every entry.

use super::{id_arg, load_config, refresh};
use crate::Network;
use clap::Args;
use registry_core::Entry;
use registry_sdk::{CtlBlobs, Pinned, RpcChain, pin_entry, resolve_or_cache};
use serde_json::json;
use std::collections::BTreeSet;
use std::process::ExitCode;

#[derive(Args)]
pub struct Cmd {
    /// Program account (base58)
    #[arg(required_unless_present = "all", conflicts_with = "all")]
    program: Option<String>,
    /// Pin every entry of the registry
    #[arg(long)]
    all: bool,
}

pub fn run(c: Cmd, network: Network, as_json: bool) -> Result<ExitCode, String> {
    let cfg = load_config(network)?;
    let entries: Vec<Entry> = match &c.program {
        Some(p) => {
            let chain = RpcChain::new(&cfg.sequencer_url).map_err(|e| e.to_string())?;
            let (r, _) =
                resolve_or_cache(&chain, None, &cfg, id_arg(p)?).map_err(|e| e.to_string())?;
            vec![r.entry.ok_or_else(|| format!("{p} is not registered"))?]
        }
        None => refresh(network, false)?
            .0
            .entries
            .into_values()
            .map(|i| i.entry)
            .collect(),
    };
    let blobs = CtlBlobs::new(&cfg);
    let (mut seen, mut rows, mut bad) = (BTreeSet::new(), vec![], 0);
    for e in &entries {
        for p in pin_entry(&blobs, e)
            .into_iter()
            .filter(|p| seen.insert(p.cid.clone()))
        {
            bad += u32::from(p.result.is_err());
            rows.push((bs58::encode(e.program.0).into_string(), p));
        }
    }
    if as_json {
        let v: Vec<_> = rows.iter().map(|(prog, p)| row(prog, p)).collect();
        println!(
            "{}",
            json!({"pinned": rows.len() as u32 - bad, "failed": bad, "items": v})
        );
    } else {
        for (prog, p) in &rows {
            match &p.result {
                Ok(n) => println!(
                    "pinned  {prog}  {}  {}  {n} bytes, sha256 ok",
                    p.what, p.cid
                ),
                Err(r) => println!("FAILED  {prog}  {}  {}  {r}", p.what, p.cid),
            }
        }
        println!("{} pinned, {bad} failed", rows.len() as u32 - bad);
    }
    Ok(if bad == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn row(program: &str, p: &Pinned) -> serde_json::Value {
    match &p.result {
        Ok(n) => {
            json!({"program": program, "what": p.what, "cid": p.cid, "pinned": true, "bytes": n})
        }
        Err(r) => {
            json!({"program": program, "what": p.what, "cid": p.cid, "pinned": false, "reason": r})
        }
    }
}
