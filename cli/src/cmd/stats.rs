//! `stats`: adoption counts from the local index.

use super::{load_config, refresh, source_json, source_text};
use crate::Network;
use clap::Args;
use registry_sdk::{parse_exclude, stats_with_marks};
use serde_json::json;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Args)]
pub struct Cmd {
    /// Also count entries per UTC month of registration
    #[arg(long)]
    by_month: bool,
    /// Also count entries whose local verified mark still holds
    #[arg(long)]
    verified: bool,
    /// File of author account ids (base58, one per line, `#` comments) to leave out
    #[arg(long, value_name = "FILE")]
    exclude: Option<PathBuf>,
}

pub fn run(c: Cmd, network: Network, as_json: bool) -> Result<ExitCode, String> {
    let exclude = match &c.exclude {
        Some(f) => parse_exclude(
            &std::fs::read_to_string(f).map_err(|e| format!("{}: {e}", f.display()))?,
        )?,
        None => vec![],
    };
    let cfg = load_config(network)?;
    let (idx, src) = refresh(network, false)?;
    let s = stats_with_marks(&idx, &cfg, &exclude);
    if as_json {
        let mut v = json!({"total": s.total, "authors": s.authors, "image_ids": s.image_ids, "deployer": s.deployer,
                           "third_party": s.third_party, "excluded_authors": exclude.len(), "source": source_json(src)});
        if c.by_month {
            v["by_month"] = json!(s.by_month);
        }
        if c.verified {
            v["verified"] = json!(s.verified);
        }
        println!("{v}");
        return Ok(ExitCode::SUCCESS);
    }
    println!("entries        {}", s.total);
    println!("authors        {} distinct", s.authors);
    println!("image ids      {} distinct", s.image_ids);
    println!("deployer       {}", s.deployer);
    println!("third-party    {}", s.third_party);
    if c.verified {
        println!("verified       {} (local marks)", s.verified);
    }
    if c.by_month {
        for (m, n) in &s.by_month {
            println!("{m}        {n}");
        }
    }
    if !exclude.is_empty() {
        println!("excluded       {} author accounts", exclude.len());
    }
    println!("source: {}", source_text(src));
    Ok(ExitCode::SUCCESS)
}
