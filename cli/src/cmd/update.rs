//! `update`: patch an entry you authored.

use super::{
    ArchiveFlags, BuildFlags, EXIT_KEY, IdlSource, ListingFlags, id_arg, load_config, open_wallet,
    run_send,
};
use crate::Network;
use clap::Args;
use registry_core::{BuildConfig, Kind, Patch};
use registry_sdk::loader::read_header;
use registry_sdk::{ListingChange, RpcChain, UpdateArgs, find_entry, quote_update, update};
use std::process::ExitCode;

#[derive(Args)]
pub struct Cmd {
    /// The entry is a third-party one
    #[arg(long)]
    third_party: bool,
    /// Program account (base58)
    #[arg(long)]
    program: String,
    /// Account that signs, pays and authored the entry (base58)
    #[arg(long)]
    author: String,
    #[arg(long)]
    version: Option<String>,
    #[arg(long)]
    description: Option<String>,
    #[arg(long)]
    author_label: Option<String>,
    /// Replaces all tags when given
    #[arg(long = "tag")]
    tags: Vec<String>,
    #[command(flatten)]
    idl: IdlSource,
    #[arg(long)]
    source_url: Option<String>,
    /// Commit hash of the source
    #[arg(long)]
    commit: Option<String>,
    #[command(flatten)]
    archive: ArchiveFlags,
    #[command(flatten)]
    listing: ListingFlags,
    /// Take the listing off the entry
    #[arg(long, conflicts_with_all = ["listing", "listing_cid", "listing_sha256"])]
    no_listing: bool,
    #[command(flatten)]
    build: BuildFlags,
    /// Point the entry at the image id the loader holds now
    #[arg(long)]
    refresh_image: bool,
    /// Print the fee and the planned listing change, and send nothing. A listing file is checked
    /// but not uploaded
    #[arg(long)]
    dry_run: bool,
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
    // Update declares the program account but does not sign with it.
    let mut wallet = match open_wallet(&cfg, author, None)? {
        Ok(w) => w,
        Err(msg) => {
            eprintln!("{msg}");
            return Ok(ExitCode::from(EXIT_KEY));
        }
    };
    let chain = RpcChain::new(&cfg.sequencer_url).map_err(|e| e.to_string())?;
    let mut patch = Patch {
        version: c.version,
        description: c.description,
        author_label: c.author_label,
        source_url: c.source_url,
        source_commit: c.commit,
        ..Patch::default()
    };
    if !c.tags.is_empty() {
        patch.tags = Some(c.tags);
    }
    if let Some((cid, sha)) = c.idl.resolve(&cfg)? {
        (patch.idl_cid, patch.idl_sha256) = (Some(cid), Some(sha));
    }
    if let Some((cid, sha)) = c.archive.resolve()? {
        (patch.source_cid, patch.source_sha256) = (Some(cid), Some(sha));
    }
    let listing = if c.no_listing {
        ListingChange::Clear
    } else {
        c.listing.resolve(&cfg, c.dry_run)?
    };
    listing.on_patch(&mut patch);
    if c.refresh_image {
        let h = read_header(&chain, program).map_err(|e| e.to_string())?;
        patch.image_id = Some(
            h.ok_or_else(|| format!("{} holds no program (no loader header)", c.program))?
                .image_id,
        );
    }
    let b = c.build;
    if [&b.builder, &b.manifest, &b.bin, &b.features]
        .iter()
        .any(|f| f.is_some())
    {
        // A patch replaces the whole recipe, so start from the one on chain.
        let cur = find_entry(&chain, &cfg, kind, program, author)
            .map_err(|e| e.to_string())?
            .ok_or("no entry to update")?
            .build;
        patch.build = Some(BuildConfig {
            builder: b.builder.unwrap_or(cur.builder),
            manifest_path: b.manifest.unwrap_or(cur.manifest_path),
            bin: b.bin.unwrap_or(cur.bin),
            features: b.features.unwrap_or(cur.features),
            locked: cur.locked,
        });
    }
    if patch == Patch::default() {
        return Err("nothing to update: give at least one field to change".into());
    }
    let args = UpdateArgs {
        kind,
        program,
        patch,
    };
    let q = quote_update(&cfg, &mut wallet, &args).map_err(|e| e.to_string())?;
    run_send(program, kind, as_json, c.dry_run, &listing, q, || {
        update(&chain, &cfg, &mut wallet, &args)
    })
}
