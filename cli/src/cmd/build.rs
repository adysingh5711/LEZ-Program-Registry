//! `build`: reproducible container build of a local checkout; prints the image id.

use super::load_config;
use crate::{NetFlags, Network};
use clap::Args;
use registry_core::BuildConfig;
use registry_sdk::{
    CtlBlobs, Sandbox, archive, doctor::builder_tag, image_id, rebuild_with, upload_archive,
    user_elf,
};
use serde_json::json;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Args)]
pub struct Cmd {
    /// Path of the guest manifest, relative to the checkout
    #[arg(long)]
    manifest: String,
    /// Binary name
    #[arg(long)]
    bin: String,
    /// Cargo features
    #[arg(long, default_value = "")]
    features: String,
    /// Builder image tag (default: BUILDER_TAG from pins.conf)
    #[arg(long)]
    builder: Option<String>,
    /// Checkout to build
    #[arg(long, default_value = ".")]
    src: PathBuf,
    /// Output folder, must be empty or new (default: .lez/build/<bin>, replaced on each run)
    #[arg(long)]
    out: Option<PathBuf>,
    /// Instead of building: upload a source archive of --commit (git archive plus vendored guest
    /// dependencies) to your storage node and print its CID and SHA-256
    #[arg(long)]
    archive: bool,
    /// Commit to archive
    #[arg(long, default_value = "HEAD", requires = "archive")]
    commit: String,
}

pub fn run(c: Cmd, network: Network, as_json: bool, net: &NetFlags) -> Result<ExitCode, String> {
    let cfg = BuildConfig {
        builder: c.builder.unwrap_or_else(|| builder_tag().into()),
        manifest_path: c.manifest,
        bin: c.bin,
        features: c.features,
        locked: true,
    };
    if c.archive {
        let bytes = archive(&c.src, &c.commit, &cfg).map_err(|e| e.to_string())?;
        let (cid, sha) = upload_archive(&CtlBlobs::new(&load_config(network)?), &bytes)
            .map_err(|e| e.to_string())?;
        let sha = hex::encode(sha);
        if as_json {
            println!(
                "{}",
                json!({"cid": cid, "sha256": sha, "bytes": bytes.len()})
            );
        } else {
            println!("cid {cid}\nsha256 {sha}\n{} bytes", bytes.len());
        }
        return Ok(ExitCode::SUCCESS);
    }
    let out = match c.out {
        Some(o) => o,
        None => {
            let d = c.src.join(".lez/build").join(&cfg.bin);
            std::fs::remove_dir_all(&d).ok(); // our own scratch folder
            d
        }
    };
    // Your own checkout is not vendored and needs crates.io and maybe the image; `verify` builds with the strict default.
    // --offline closes both; --builder-local loads the image from a tar instead of pulling it.
    let sb = Sandbox {
        allow_crates_io: !net.offline,
        allow_image_pull: !net.offline && net.builder_local.is_none(),
        builder_tar: net.builder_local.clone(),
        ..Sandbox::default()
    };
    let elf = rebuild_with(&c.src, &cfg, &out, &sb).map_err(|e| e.to_string())?;
    let bin = std::fs::read(&elf).map_err(|e| e.to_string())?;
    let id = hex::encode(
        image_id(user_elf(&bin).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?,
    );
    if as_json {
        println!(
            "{}",
            json!({"image_id": id, "elf": elf, "builder": cfg.builder})
        );
    } else {
        println!("image_id {id}\nelf {}", elf.display());
    }
    Ok(ExitCode::SUCCESS)
}
