pub mod config;
pub mod register;
pub mod update;

use crate::Network;
use clap::Args;
use registry_sdk::config::{config_path, parse_id};
use registry_sdk::config::Id;
use registry_core::Kind;
use registry_sdk::{Config, CtlBlobs, Effect, Quote, Receipt, SdkError, Wallet, keys_available, publish_idl};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::ExitCode;

/// Exit codes: 1 error, 2 missing wallet key, 3 transaction not applied.
pub const EXIT_KEY: u8 = 2;
pub const EXIT_NOT_APPLIED: u8 = 3;

pub fn load_config(network: Network) -> Result<Config, String> {
    let Some(path) = config_path() else { return Ok(network.defaults()) };
    if path.exists() { Config::load(&path).map_err(|e| format!("{}: {e}", path.display())) } else { Ok(network.defaults()) }
}

pub fn id_arg(s: &str) -> Result<Id, String> {
    parse_id(s).ok_or_else(|| format!("not a 32-byte base58 id: {s}"))
}

fn sha_arg(s: &str) -> Result<[u8; 32], String> {
    hex::decode(s).ok().and_then(|v| v.try_into().ok()).ok_or_else(|| format!("not a 64-digit hex SHA-256: {s}"))
}

/// Where the IDL comes from: a file (published first) or a CID with its SHA-256.
#[derive(Args)]
pub struct IdlSource {
    /// IDL JSON file, uploaded to Logos Storage before sending
    #[arg(long, conflicts_with_all = ["idl_cid", "idl_sha256"])]
    idl: Option<PathBuf>,
    /// CID of an IDL that is already published
    #[arg(long, requires = "idl_sha256")]
    idl_cid: Option<String>,
    /// SHA-256 (hex) of the canonical IDL bytes
    #[arg(long, requires = "idl_cid")]
    idl_sha256: Option<String>,
}

impl IdlSource {
    pub fn resolve(&self, cfg: &Config) -> Result<Option<(String, [u8; 32])>, String> {
        if let Some(f) = &self.idl {
            let bytes = std::fs::read(f).map_err(|e| format!("{}: {e}", f.display()))?;
            return publish_idl(&CtlBlobs::new(cfg), &bytes).map(Some).map_err(|e| e.to_string());
        }
        match (&self.idl_cid, &self.idl_sha256) {
            (Some(c), Some(h)) => Ok(Some((c.clone(), sha_arg(h)?))),
            _ => Ok(None),
        }
    }
}

/// The build recipe flags shared by `register` and `update`.
#[derive(Args)]
pub struct BuildFlags {
    /// Builder image reference
    #[arg(long)]
    pub builder: Option<String>,
    /// Path of the guest manifest
    #[arg(long)]
    pub manifest: Option<String>,
    /// Binary name
    #[arg(long)]
    pub bin: Option<String>,
    /// Cargo features
    #[arg(long)]
    pub features: Option<String>,
}

/// Source archive pointer.
#[derive(Args)]
pub struct ArchiveFlags {
    /// CID of the source archive on Logos Storage
    #[arg(long, requires = "source_sha256")]
    pub source_archive: Option<String>,
    /// SHA-256 (hex) of that archive
    #[arg(long, requires = "source_archive")]
    pub source_sha256: Option<String>,
}

impl ArchiveFlags {
    pub fn resolve(&self) -> Result<Option<(String, [u8; 32])>, String> {
        match (&self.source_archive, &self.source_sha256) {
            (Some(c), Some(h)) => Ok(Some((c.clone(), sha_arg(h)?))),
            _ => Ok(None),
        }
    }
}

/// Open the wallet for `author`. A wallet or key that is missing is a plain message and exit 2.
pub fn open_wallet(cfg: &Config, author: Id, need_program: Option<Id>) -> Result<Result<Wallet, String>, String> {
    let w = Wallet::open(cfg, author).map_err(|e| e.to_string())?;
    let k = keys_available(&w, author, need_program.unwrap_or(author));
    if !k.author {
        return Ok(Err(format!("The wallet has no key for the author account {}. Import it or pick another --author.", bs58::encode(author).into_string())));
    }
    if let Some(p) = need_program.filter(|_| !k.program) {
        return Ok(Err(format!(
            "Deployer entry needs the program account key {}. Use --third-party, or import that key into the wallet.",
            bs58::encode(p).into_string()
        )));
    }
    Ok(Ok(w))
}

pub fn kind_name(k: Kind) -> &'static str {
    match k {
        Kind::Deployer => "deployer",
        Kind::ThirdParty => "third-party",
    }
}

fn effect_name(e: Effect) -> &'static str {
    match e {
        Effect::Applied => "applied",
        Effect::NotApplied => "not applied",
        Effect::Unknown => "unknown",
    }
}

fn fee_line(q: &Quote) -> String {
    format!("fee {} (reserve {}), {} cycles, gas limit {}", q.fee, q.reserve, q.cycles, q.gas_limit)
}

fn quote_json(q: &Quote) -> Value {
    json!({"cycles": q.cycles, "gas_limit": q.gas_limit, "fee": q.fee.to_string(), "reserve": q.reserve.to_string()})
}

/// Print the fee line, send unless `dry`, print the receipt. Exit 3 when the chain shows no change.
pub fn run_send(
    program: Id, kind: Kind, as_json: bool, dry: bool, q: Quote, send: impl FnOnce() -> Result<Receipt, SdkError>,
) -> Result<ExitCode, String> {
    let prog = bs58::encode(program).into_string();
    if dry {
        if as_json {
            println!("{}", json!({"program": prog, "kind": kind_name(kind), "dry_run": true, "quote": quote_json(&q)}));
        } else {
            println!("dry run, nothing sent: {}", fee_line(&q));
        }
        return Ok(ExitCode::SUCCESS);
    }
    if !as_json {
        println!("{}", fee_line(&q));
    }
    let r = send().map_err(|e| e.to_string())?;
    let (tx, eff) = (hex::encode(r.tx), effect_name(r.effect));
    if as_json {
        println!("{}", json!({"tx": tx, "program": prog, "kind": kind_name(kind), "effect": eff, "quote": quote_json(&q)}));
    } else {
        println!("tx {tx}\n{} {prog}: {eff}", kind_name(kind));
    }
    Ok(match r.effect {
        Effect::NotApplied => ExitCode::from(EXIT_NOT_APPLIED),
        _ => ExitCode::SUCCESS,
    })
}
