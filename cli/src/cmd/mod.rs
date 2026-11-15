pub mod about;
pub mod apply;
pub mod build;
pub mod config;
pub mod doctor;
pub mod idl;
pub mod list;
pub mod listing;
pub mod pin;
pub mod register;
pub mod search;
pub mod show;
pub mod stats;
pub mod sync;
pub mod update;
pub mod verify;

use crate::Network;
use clap::Args;
use registry_core::Kind;
use registry_sdk::author::PLACEHOLDER_CID;
use registry_sdk::config::Id;
use registry_sdk::config::{config_path, parse_id};
use registry_sdk::{
    Config, CtlBlobs, Effect, Hit, Index, ListingChange, ListingSource, Quote, Receipt, RpcChain,
    SdkError, Source, Wallet, check_listing, keys_available, publish_idl, publish_listing,
};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::ExitCode;

/// Exit codes: 1 error, 2 missing wallet key, 3 transaction not applied.
pub const EXIT_KEY: u8 = 2;
pub const EXIT_NOT_APPLIED: u8 = 3;

pub fn load_config(network: Network) -> Result<Config, String> {
    let Some(path) = config_path() else {
        return Ok(network.defaults());
    };
    if path.exists() {
        Config::load(&path).map_err(|e| format!("{}: {e}", path.display()))
    } else {
        Ok(network.defaults())
    }
}

pub fn id_arg(s: &str) -> Result<Id, String> {
    parse_id(s).ok_or_else(|| format!("not a 32-byte base58 id: {s}"))
}

fn sha_arg(s: &str) -> Result<[u8; 32], String> {
    hex::decode(s)
        .ok()
        .and_then(|v| v.try_into().ok())
        .ok_or_else(|| format!("not a 64-digit hex SHA-256: {s}"))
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
            return publish_idl(&CtlBlobs::new(cfg), &bytes)
                .map(Some)
                .map_err(|e| e.to_string());
        }
        match (&self.idl_cid, &self.idl_sha256) {
            (Some(c), Some(h)) => Ok(Some((c.clone(), sha_arg(h)?))),
            _ => Ok(None),
        }
    }
}

/// What an SDK error says, without the `config:` label, for the messages an author reads.
pub fn plain(e: SdkError) -> String {
    match e {
        SdkError::Config(m) => m,
        e => e.to_string(),
    }
}

/// The listing of an entry: a source file that is published first, or a pair that already is.
#[derive(Args)]
pub struct ListingFlags {
    /// Listing source (a TOML file or folder with an icon, description and links). Checked, then
    /// uploaded to Logos Storage before sending. See docs/listing.md
    #[arg(long, value_name = "FILE", conflicts_with_all = ["listing_cid", "listing_sha256"])]
    pub listing: Option<PathBuf>,
    /// CID of a listing manifest that is already published
    #[arg(long, requires = "listing_sha256")]
    pub listing_cid: Option<String>,
    /// SHA-256 (hex) of the canonical manifest bytes
    #[arg(long, requires = "listing_cid")]
    pub listing_sha256: Option<String>,
}

impl ListingFlags {
    /// Offline: read the source and run every rule, so a bad icon fails before anything is uploaded.
    pub fn check(&self) -> Result<(), String> {
        if let Some(f) = &self.listing {
            let (src, base) = ListingSource::load(f).map_err(plain)?;
            check_listing(&src, &base).map_err(plain)?;
        }
        Ok(())
    }

    /// `Leave` when no flag is given. On a dry run nothing is uploaded: the pair is a placeholder.
    pub fn resolve(&self, cfg: &Config, dry: bool) -> Result<ListingChange, String> {
        if let Some(f) = &self.listing {
            let (src, base) = ListingSource::load(f).map_err(plain)?;
            if dry {
                check_listing(&src, &base).map_err(plain)?;
                return Ok(ListingChange::Set(PLACEHOLDER_CID.into(), [0; 32]));
            }
            let (cid, sha) = publish_listing(&CtlBlobs::new(cfg), &src, &base).map_err(plain)?;
            return Ok(ListingChange::Set(cid, sha));
        }
        match (&self.listing_cid, &self.listing_sha256) {
            (Some(c), Some(h)) => Ok(ListingChange::Set(c.clone(), sha_arg(h)?)),
            _ => Ok(ListingChange::Leave),
        }
    }
}

/// The planned pointer change for a person: `None` when nothing is planned.
fn listing_text(l: &ListingChange, dry: bool) -> Option<String> {
    match l {
        ListingChange::Leave => None,
        ListingChange::Clear => Some("clear (the entry will have no listing)".into()),
        ListingChange::Set(c, _) if c == PLACEHOLDER_CID => {
            Some("set (new manifest, uploaded when you send)".into())
        }
        ListingChange::Set(c, h) => Some(format!(
            "set {c} (sha256 {}){}",
            hex::encode(h),
            if dry { "" } else { ", uploaded" }
        )),
    }
}

fn listing_json(l: &ListingChange) -> Value {
    match l {
        ListingChange::Leave => json!(null),
        ListingChange::Clear => json!({"change": "clear"}),
        ListingChange::Set(c, _) if c == PLACEHOLDER_CID => {
            json!({"change": "set", "cid": null, "sha256": null, "pending": true})
        }
        ListingChange::Set(c, h) => {
            json!({"change": "set", "cid": c, "sha256": hex::encode(h), "pending": false})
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
pub fn open_wallet(
    cfg: &Config,
    author: Id,
    need_program: Option<Id>,
) -> Result<Result<Wallet, String>, String> {
    let w = Wallet::open(cfg, author).map_err(|e| e.to_string())?;
    let k = keys_available(&w, author, need_program.unwrap_or(author));
    if !k.author {
        return Ok(Err(format!(
            "The wallet has no key for the author account {}. Import it or pick another --author.",
            bs58::encode(author).into_string()
        )));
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
    format!(
        "fee {} (reserve {}), {} cycles, gas limit {}",
        q.fee, q.reserve, q.cycles, q.gas_limit
    )
}

fn quote_json(q: &Quote) -> Value {
    json!({"cycles": q.cycles, "gas_limit": q.gas_limit, "fee": q.fee.to_string(), "reserve": q.reserve.to_string()})
}

/// Print the fee line, send unless `dry`, print the receipt. Exit 3 when the chain shows no change.
pub fn run_send(
    program: Id,
    kind: Kind,
    as_json: bool,
    dry: bool,
    listing: &ListingChange,
    q: Quote,
    send: impl FnOnce() -> Result<Receipt, SdkError>,
) -> Result<ExitCode, String> {
    let prog = bs58::encode(program).into_string();
    let note = listing_text(listing, dry);
    if dry {
        if as_json {
            println!(
                "{}",
                json!({"program": prog, "kind": kind_name(kind), "dry_run": true, "quote": quote_json(&q), "listing": listing_json(listing)})
            );
        } else {
            if let Some(n) = &note {
                println!("listing: {n}");
            }
            println!("dry run, nothing sent: {}", fee_line(&q));
        }
        return Ok(ExitCode::SUCCESS);
    }
    if !as_json {
        if let Some(n) = &note {
            println!("listing: {n}");
        }
        println!("{}", fee_line(&q));
    }
    let r = send().map_err(|e| e.to_string())?;
    let (tx, eff) = (hex::encode(r.tx), effect_name(r.effect));
    if as_json {
        println!(
            "{}",
            json!({"tx": tx, "program": prog, "kind": kind_name(kind), "effect": eff, "quote": quote_json(&q), "listing": listing_json(listing)})
        );
    } else {
        println!("tx {tx}\n{} {prog}: {eff}", kind_name(kind));
    }
    Ok(match r.effect {
        Effect::NotApplied => ExitCode::from(EXIT_NOT_APPLIED),
        _ => ExitCode::SUCCESS,
    })
}

/// Sync the local index (live, or the cache with its age when the sequencer is down).
pub fn refresh(network: Network, full: bool) -> Result<(Index, Source), String> {
    let cfg = load_config(network)?;
    let chain = RpcChain::new(&cfg.sequencer_url).map_err(|e| e.to_string())?;
    registry_sdk::list(&chain, &cfg, full).map_err(|e| e.to_string())
}

pub fn source_text(s: Source) -> String {
    match s {
        Source::Live => "live".into(),
        Source::Cache { age_secs } => format!("cache, synced {age_secs}s ago"),
    }
}

pub fn source_json(s: Source) -> Value {
    match s {
        Source::Live => json!("live"),
        Source::Cache { age_secs } => json!({"cache_age_secs": age_secs}),
    }
}

/// One row per hit: seq, name, version, kind, program. Shared by `list` and `search`.
pub fn print_hits(hits: &[Hit], src: Source, as_json: bool) {
    if as_json {
        let rows: Vec<Value> = hits
            .iter()
            .map(|h| {
                let e = h.entry;
                json!({"seq": e.seq, "name": e.name, "version": e.version, "kind": kind_name(h.kind), "program": bs58::encode(h.program).into_string(),
                       "author": bs58::encode(e.author.0).into_string(), "author_label": e.author_label, "tags": e.tags, "no_program": h.no_program})
            })
            .collect();
        println!(
            "{}",
            json!({"source": source_json(src), "count": rows.len(), "entries": rows})
        );
        return;
    }
    for h in hits {
        let e = h.entry;
        let note = if h.no_program {
            "  [no program at this account]"
        } else {
            ""
        };
        println!(
            "{:>4}  {}  {}  {}  {}{note}",
            e.seq,
            e.name,
            e.version,
            kind_name(h.kind),
            bs58::encode(h.program).into_string()
        );
    }
    println!("{} entries (source: {})", hits.len(), source_text(src));
}
