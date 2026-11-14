//! `doctor`: PASS, WARN or FAIL per dependency, with a fix hint. Exit 1 on any FAIL.

use super::load_config;
use crate::Network;
use registry_sdk::{RpcChain, Status, checks};
use serde_json::json;
use std::process::ExitCode;

fn word(s: Status) -> &'static str {
    match s {
        Status::Pass => "PASS",
        Status::Warn => "WARN",
        Status::Fail => "FAIL",
    }
}

pub fn run(network: Network, as_json: bool) -> Result<ExitCode, String> {
    let cfg = load_config(network)?;
    let chain = RpcChain::new(&cfg.sequencer_url).map_err(|e| e.to_string())?;
    let all = checks(&chain, &cfg);
    let failed = all.iter().any(|c| c.status == Status::Fail);
    if as_json {
        let rows: Vec<_> = all
            .iter()
            .map(|c| json!({"name": c.name, "status": word(c.status), "detail": c.detail, "hint": c.hint}))
            .collect();
        println!("{}", json!({"ok": !failed, "checks": rows}));
    } else {
        for c in &all {
            println!("{}  {:<9} {}", word(c.status), c.name, c.detail);
            if !c.hint.is_empty() {
                println!("      fix: {}", c.hint);
            }
        }
    }
    Ok(if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}
