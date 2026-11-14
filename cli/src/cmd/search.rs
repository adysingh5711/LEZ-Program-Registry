//! `search`: filter the synced index by name, author or tag. Facts only, no ranking (ADR-20).

use super::{print_hits, refresh};
use crate::Network;
use clap::Args;
use registry_sdk::{Query, search};
use std::process::ExitCode;

#[derive(Args)]
pub struct Cmd {
    /// Case-insensitive part of the name
    #[arg(long)]
    name: Option<String>,
    /// Author account (base58 or hex) or exact author label
    #[arg(long)]
    author: Option<String>,
    /// Exact tag
    #[arg(long)]
    tag: Option<String>,
}

pub fn run(c: Cmd, network: Network, as_json: bool) -> Result<ExitCode, String> {
    if c.name.is_none() && c.author.is_none() && c.tag.is_none() {
        return Err("give --name, --author or --tag (use `list` for everything)".into());
    }
    let (idx, src) = refresh(network, false)?;
    print_hits(
        &search(
            &idx,
            &Query {
                name: c.name,
                author: c.author,
                tag: c.tag,
            },
        ),
        src,
        as_json,
    );
    Ok(ExitCode::SUCCESS)
}
