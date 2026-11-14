//! `sync`: refresh the local index. `--full` re-reads every entry.

use super::refresh;
use crate::Network;
use clap::Args;
use registry_sdk::Source;
use serde_json::json;
use std::process::ExitCode;

#[derive(Args)]
pub struct Cmd {
    /// Re-read every entry instead of only the new ones
    #[arg(long)]
    full: bool,
}

pub fn run(c: Cmd, network: Network, as_json: bool) -> Result<ExitCode, String> {
    let (idx, src) = refresh(network, c.full)?;
    let n = idx.entries.len();
    match (as_json, src) {
        (true, Source::Live) => println!(
            "{}",
            json!({"entries": n, "source": "live", "full": c.full})
        ),
        (true, Source::Cache { age_secs }) => println!(
            "{}",
            json!({"entries": n, "source": {"cache_age_secs": age_secs}, "full": c.full})
        ),
        (false, Source::Live) => println!("synced: {n} entries"),
        (false, Source::Cache { age_secs }) => {
            println!("sequencer unreachable: {n} entries from the cache, synced {age_secs}s ago")
        }
    }
    Ok(ExitCode::SUCCESS)
}
