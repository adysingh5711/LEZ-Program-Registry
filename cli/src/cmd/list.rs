//! `list`: sync, then print the whole index.

use super::{print_hits, refresh};
use crate::Network;
use registry_sdk::{Query, search};
use std::process::ExitCode;

pub fn run(network: Network, as_json: bool) -> Result<ExitCode, String> {
    let (idx, src) = refresh(network, false)?;
    print_hits(&search(&idx, &Query::default()), src, as_json);
    Ok(ExitCode::SUCCESS)
}
