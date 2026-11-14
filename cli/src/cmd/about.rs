//! `about`: every optional network use and its off switch, and the promise that nothing else is sent.

use registry_sdk::DISCLOSURES;
use serde_json::json;
use std::process::ExitCode;

const NO_ANALYTICS: &str = "No analytics are collected.";

pub fn run(as_json: bool) -> Result<ExitCode, String> {
    if as_json {
        let rows: Vec<_> = DISCLOSURES
            .iter()
            .map(|(what, off)| json!({"what": what, "off_switch": off}))
            .collect();
        println!("{}", json!({"disclosures": rows, "note": NO_ANALYTICS}));
        return Ok(ExitCode::SUCCESS);
    }
    println!(
        "Besides your own sequencer and storage node, these are the only network uses, all off by default:"
    );
    for (what, off) in DISCLOSURES {
        println!("  {what} Off: {off}");
    }
    println!("{NO_ANALYTICS}");
    Ok(ExitCode::SUCCESS)
}
