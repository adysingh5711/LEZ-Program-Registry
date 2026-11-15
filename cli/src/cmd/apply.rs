//! `apply`: make the chain match `lez-registry.toml`. Registers, sends a patch of the changed fields, or does nothing.

use super::{EXIT_KEY, id_arg, load_config, open_wallet, plain, run_send};
use crate::Network;
use clap::Args;
use registry_core::{Kind, Patch};
use registry_sdk::idl::blob_cache_dir;
use registry_sdk::loader::read_header;
use registry_sdk::{
    Action, CtlBlobs, ListingChange, Manifest, RpcChain, UpdateArgs, check_listing, find_entry,
    idl_sha256, plan, plan_listing, publish_idl, quote, quote_update, register, resolve, update,
};
use serde_json::json;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Args)]
pub struct Cmd {
    /// The manifest
    #[arg(short = 'f', long, default_value = "lez-registry.toml")]
    file: PathBuf,
    /// Account that signs, pays and authors (base58). A public id, not a key
    #[arg(long)]
    author: String,
    /// Print the action and send nothing. Needs no key, so CI can run it
    #[arg(long)]
    dry_run: bool,
}

fn changed(p: &Patch) -> Vec<&'static str> {
    let set = [
        ("version", p.version.is_some()),
        ("description", p.description.is_some()),
        ("tags", p.tags.is_some()),
        ("author_label", p.author_label.is_some()),
        ("idl", p.idl_sha256.is_some()),
        ("image_id", p.image_id.is_some()),
        ("source_url", p.source_url.is_some()),
        ("commit", p.source_commit.is_some()),
        ("source_archive", p.source_sha256.is_some()),
        ("build", p.build.is_some()),
        ("listing", p.listing_sha256.is_some()),
    ];
    set.into_iter()
        .filter_map(|(n, s)| s.then_some(n))
        .collect()
}

pub fn run(c: Cmd, network: Network, as_json: bool) -> Result<ExitCode, String> {
    let cfg = load_config(network)?;
    let text =
        std::fs::read_to_string(&c.file).map_err(|e| format!("{}: {e}", c.file.display()))?;
    let m = Manifest::parse(&text).map_err(|e| e.to_string())?;
    let (program, author, kind) = (
        m.program_id().map_err(|e| e.to_string())?,
        id_arg(&c.author)?,
        m.kind().map_err(|e| e.to_string())?,
    );
    let base = c.file.parent().unwrap_or(".".as_ref());
    // A bad listing fails now, before the IDL is uploaded.
    if let Some(l) = &m.listing {
        check_listing(l, base).map_err(plain)?;
    }
    let idl_file = c.file.parent().unwrap_or(".".as_ref()).join(&m.idl);
    let idl_bytes = std::fs::read(&idl_file).map_err(|e| format!("{}: {e}", idl_file.display()))?;
    let sha = idl_sha256(&idl_bytes).map_err(|e| e.to_string())?;

    let chain = RpcChain::new(&cfg.sequencer_url).map_err(|e| e.to_string())?;
    let image_id = read_header(&chain, program)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("{} holds no program (no loader header)", m.program))?
        .image_id;
    let current = match kind {
        Kind::Deployer => {
            resolve(&chain, None, &cfg, program)
                .map_err(|e| e.to_string())?
                .entry
        }
        Kind::ThirdParty => {
            find_entry(&chain, &cfg, kind, program, author).map_err(|e| e.to_string())?
        }
    };
    // The IDL goes to storage only when the entry has none yet or its hash differs, and never on a dry run.
    let cid = match &current {
        Some(e) if e.idl_sha256 == sha => e.idl_cid.clone(),
        _ if c.dry_run => String::new(),
        _ => {
            publish_idl(&CtlBlobs::new(&cfg), &idl_bytes)
                .map_err(|e| e.to_string())?
                .0
        }
    };
    // The listing is compared by hash. Files the entry's manifest already names are not uploaded again,
    // and a dry run uploads nothing. No `[listing]` table: the entry's listing is left alone.
    let listing = match &m.listing {
        Some(l) => {
            let cur = current
                .as_ref()
                .map(|e| (e.listing_cid.as_str(), e.listing_sha256));
            let cache = blob_cache_dir(
                std::env::var("XDG_CACHE_HOME").ok(),
                std::env::var("HOME").ok(),
            );
            plan_listing(
                Some(&CtlBlobs::new(&cfg)),
                l,
                base,
                cur,
                cache.as_deref(),
                c.dry_run,
            )
            .map_err(plain)?
        }
        None => ListingChange::Leave,
    };
    let action = plan(&m, author, current.as_ref(), &cid, sha, image_id, &listing)
        .map_err(|e| e.to_string())?;

    let (name, fields) = match &action {
        Action::Register(_) => ("register", vec![]),
        Action::Update(p) => ("update", changed(p)),
        Action::UpToDate => ("up to date", vec![]),
    };
    if as_json {
        println!(
            "{}",
            json!({"action": name.replace(' ', "_"), "changed": fields, "dry_run": c.dry_run})
        );
    } else if fields.is_empty() {
        println!("{name}: {}", m.name);
    } else {
        println!("{name}: {} ({})", m.name, fields.join(", "));
    }
    if action == Action::UpToDate {
        return Ok(ExitCode::SUCCESS);
    }
    let need_program =
        (matches!(action, Action::Register(_)) && kind == Kind::Deployer).then_some(program);
    let mut wallet = match open_wallet(&cfg, author, need_program) {
        Ok(Ok(w)) => w,
        Ok(Err(msg)) | Err(msg) if c.dry_run => {
            // ponytail: a dry run without a wallet shows the action only; the fee quote needs a key to simulate.
            if !as_json {
                println!("no fee quote: {msg}");
            }
            return Ok(ExitCode::SUCCESS);
        }
        Ok(Err(msg)) => {
            eprintln!("{msg}");
            return Ok(ExitCode::from(EXIT_KEY));
        }
        Err(e) => return Err(e),
    };
    match action {
        Action::Register(args) => {
            let q = quote(&cfg, &mut wallet, &args).map_err(|e| e.to_string())?;
            run_send(program, kind, as_json, c.dry_run, &listing, q, || {
                register(&chain, &cfg, &mut wallet, &args)
            })
        }
        Action::Update(patch) => {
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
        Action::UpToDate => unreachable!(),
    }
}
