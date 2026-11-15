//! `register`: create a deployer or third-party entry.

use super::{
    ArchiveFlags, BuildFlags, EXIT_KEY, IdlSource, ListingFlags, id_arg, load_config, open_wallet,
    run_send,
};
use crate::Network;
use clap::Args;
use registry_core::{BuildConfig, EntryFields, Kind};
use registry_sdk::loader::read_header;
use registry_sdk::{Quote, RegisterArgs, RpcChain, SdkError, quote, register};
use std::process::ExitCode;

#[derive(Args)]
pub struct Cmd {
    /// Register a program you did not deploy (only the author key signs)
    #[arg(long)]
    third_party: bool,
    /// Program account (base58)
    #[arg(long)]
    program: String,
    /// Account that signs, pays and authors (base58)
    #[arg(long)]
    author: String,
    #[arg(long)]
    name: String,
    #[arg(long)]
    version: String,
    #[arg(long)]
    description: String,
    #[arg(long)]
    author_label: String,
    /// Up to 8 tags
    #[arg(long = "tag")]
    tags: Vec<String>,
    #[command(flatten)]
    idl: IdlSource,
    #[arg(long, default_value = "")]
    source_url: String,
    /// Commit hash of the source
    #[arg(long, default_value = "")]
    commit: String,
    #[command(flatten)]
    archive: ArchiveFlags,
    #[command(flatten)]
    listing: ListingFlags,
    #[command(flatten)]
    build: BuildFlags,
    /// Print the fee and the planned listing change, and send nothing. A listing file is checked
    /// but not uploaded
    #[arg(long)]
    dry_run: bool,
    /// TEST ONLY: skip the key check and send even when the wallet simulation refuses, so the chain
    /// runs the refusal itself (e2e). It costs the sender a fee and the entry is not written.
    #[arg(long, hide = true)]
    force_send: bool,
}

pub fn run(c: Cmd, network: Network, as_json: bool) -> Result<ExitCode, String> {
    let cfg = load_config(network)?;
    let (program, author) = (id_arg(&c.program)?, id_arg(&c.author)?);
    // A bad listing file fails now, before the wallet is opened or anything is uploaded.
    c.listing.check()?;
    let kind = if c.third_party {
        Kind::ThirdParty
    } else {
        Kind::Deployer
    };
    let mut wallet = match open_wallet(
        &cfg,
        author,
        (kind == Kind::Deployer && !c.force_send).then_some(program),
    )? {
        Ok(w) => w,
        Err(msg) => {
            eprintln!("{msg}");
            return Ok(ExitCode::from(EXIT_KEY));
        }
    };
    if c.force_send {
        wallet.force_send();
    }
    let chain = RpcChain::new(&cfg.sequencer_url).map_err(|e| e.to_string())?;
    let header = read_header(&chain, program).map_err(|e| e.to_string())?;
    let image_id = header
        .ok_or_else(|| format!("{} holds no program (no loader header)", c.program))?
        .image_id;
    let (idl_cid, idl_sha256) = c
        .idl
        .resolve(&cfg)?
        .ok_or("give --idl <file>, or --idl-cid with --idl-sha256")?;
    let (source_cid, source_sha256) = c.archive.resolve()?.unzip();
    let listing = c.listing.resolve(&cfg, c.dry_run)?;
    let (listing_cid, listing_sha256) = listing.for_register();
    let b = c.build;
    let fields = EntryFields {
        name: c.name,
        version: c.version,
        author_label: c.author_label,
        description: c.description,
        tags: c.tags,
        idl_cid,
        idl_sha256,
        listing_cid,
        listing_sha256,
        image_id,
        source_url: c.source_url,
        source_commit: c.commit,
        source_cid,
        source_sha256,
        build: BuildConfig {
            builder: b.builder.unwrap_or_default(),
            manifest_path: b.manifest.unwrap_or_default(),
            bin: b.bin.unwrap_or_default(),
            features: b.features.unwrap_or_default(),
            locked: true,
        },
    };
    let args = RegisterArgs {
        kind,
        program,
        fields,
    };
    let q = match quote(&cfg, &mut wallet, &args) {
        // Forced: the refusal is shown, then sent anyway (nothing is quoted).
        Err(SdkError::Tx(why)) if c.force_send && !c.dry_run => {
            eprintln!("simulation refuses: {why}; sending anyway (--force-send)");
            Quote {
                cycles: 0,
                gas_limit: 0,
                fee: 0,
                reserve: 0,
                wire_bytes: 0,
            }
        }
        q => q.map_err(|e| e.to_string())?,
    };
    run_send(program, kind, as_json, c.dry_run, &listing, q, || {
        register(&chain, &cfg, &mut wallet, &args)
    })
}
