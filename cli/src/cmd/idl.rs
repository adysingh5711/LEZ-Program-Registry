//! `idl push | get | check`: publish an IDL, fetch the one an entry names, compare a file with the on-chain hash.

use super::{id_arg, load_config, source_json};
use crate::Network;
use clap::Subcommand;
use registry_sdk::{
    CtlBlobs, IdlStatus, RpcChain, canonical_json, idl_sha256, publish_idl, resolve_or_cache,
};
use serde_json::json;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Subcommand)]
pub enum Action {
    /// Upload an IDL (canonical form) to Logos Storage and print its CID and SHA-256
    Push { file: PathBuf },
    /// Fetch the IDL of a registered program and check it against the on-chain hash
    Get {
        /// Program account (base58)
        program: String,
        /// Write the canonical JSON here (default: stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Compare a local IDL file with the entry's on-chain SHA-256 (exit 1 on mismatch)
    Check {
        /// Program account (base58)
        program: String,
        #[arg(long)]
        file: PathBuf,
    },
}

fn read(f: &PathBuf) -> Result<Vec<u8>, String> {
    std::fs::read(f).map_err(|e| format!("{}: {e}", f.display()))
}

pub fn run(a: Action, network: Network, as_json: bool) -> Result<ExitCode, String> {
    let cfg = load_config(network)?;
    match a {
        Action::Push { file } => {
            let (cid, sha) =
                publish_idl(&CtlBlobs::new(&cfg), &read(&file)?).map_err(|e| e.to_string())?;
            let sha = hex::encode(sha);
            if as_json {
                println!("{}", json!({"cid": cid, "sha256": sha}));
            } else {
                println!("cid     {cid}\nsha256  {sha}");
            }
            Ok(ExitCode::SUCCESS)
        }
        Action::Get { program, output } => {
            let chain = RpcChain::new(&cfg.sequencer_url).map_err(|e| e.to_string())?;
            let (r, src) =
                resolve_or_cache(&chain, Some(&CtlBlobs::new(&cfg)), &cfg, id_arg(&program)?)
                    .map_err(|e| e.to_string())?;
            let e = r
                .entry
                .ok_or_else(|| format!("{program} is not registered"))?;
            let (status, reason, idl) = match r.idl {
                IdlStatus::Available(v) => ("available", String::new(), Some(v)),
                IdlStatus::Unresolvable(r) => ("unresolvable", r, None),
                IdlStatus::HashMismatch => (
                    "hash-mismatch",
                    "content does not match the on-chain SHA-256".into(),
                    None,
                ),
                IdlStatus::ParseError(r) => ("parse-error", r, None),
                IdlStatus::NotConfigured => (
                    "not-configured",
                    "no storage client configured".into(),
                    None,
                ),
            };
            let sha = hex::encode(e.idl_sha256);
            let Some(v) = idl else {
                if as_json {
                    println!(
                        "{}",
                        json!({"program": program, "status": status, "reason": reason, "sha256": sha, "source": source_json(src)})
                    );
                } else {
                    println!("idl {status}: {reason}");
                }
                return Ok(ExitCode::from(1));
            };
            let bytes = canonical_json(&serde_json::to_vec(&v).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
            if let Some(f) = &output {
                std::fs::write(f, &bytes).map_err(|e| format!("{}: {e}", f.display()))?;
            }
            if as_json {
                let idl = if output.is_none() { v } else { json!(null) };
                println!(
                    "{}",
                    json!({"program": program, "status": status, "sha256": sha, "source": source_json(src), "idl": idl})
                );
            } else if let Some(f) = output {
                println!("idl {status} (sha256 {sha}), written to {}", f.display());
            } else {
                eprintln!("idl {status} (sha256 {sha})");
                println!("{}", String::from_utf8_lossy(&bytes));
            }
            Ok(ExitCode::SUCCESS)
        }
        Action::Check { program, file } => {
            let chain = RpcChain::new(&cfg.sequencer_url).map_err(|e| e.to_string())?;
            // No storage client: only the on-chain hash is needed.
            let (r, _) = resolve_or_cache(&chain, None, &cfg, id_arg(&program)?)
                .map_err(|e| e.to_string())?;
            let e = r
                .entry
                .ok_or_else(|| format!("{program} is not registered"))?;
            let (local, chain_sha) = (
                hex::encode(idl_sha256(&read(&file)?).map_err(|e| e.to_string())?),
                hex::encode(e.idl_sha256),
            );
            let ok = local == chain_sha;
            if as_json {
                println!(
                    "{}",
                    json!({"program": program, "result": if ok { "match" } else { "mismatch" }, "file_sha256": local, "entry_sha256": chain_sha})
                );
            } else if ok {
                println!(
                    "match: {} is the IDL of {program} (sha256 {local})",
                    file.display()
                );
            } else {
                println!("mismatch: file sha256 {local}, entry sha256 {chain_sha}");
            }
            Ok(if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
    }
}
