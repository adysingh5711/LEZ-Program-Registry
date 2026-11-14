//! `build`: reproducible container build of a local checkout; prints the image id.

use clap::Args;
use registry_core::BuildConfig;
use registry_sdk::{doctor::builder_tag, image_id, rebuild};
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
    /// Builder image tag (default: BUILDER_TAG from pins.env)
    #[arg(long)]
    builder: Option<String>,
    /// Checkout to build
    #[arg(long, default_value = ".")]
    src: PathBuf,
    /// Output folder, must be empty or new (default: .lez/build/<bin>, replaced on each run)
    #[arg(long)]
    out: Option<PathBuf>,
}

pub fn run(c: Cmd, as_json: bool) -> Result<ExitCode, String> {
    let out = match c.out {
        Some(o) => o,
        None => {
            let d = c.src.join(".lez/build").join(&c.bin);
            std::fs::remove_dir_all(&d).ok(); // our own scratch folder
            d
        }
    };
    let cfg = BuildConfig {
        builder: c.builder.unwrap_or_else(|| builder_tag().into()), manifest_path: c.manifest, bin: c.bin, features: c.features, locked: true,
    };
    let elf = rebuild(&c.src, &cfg, &out).map_err(|e| e.to_string())?;
    let id = image_id(&elf).map_err(|e| e.to_string())?;
    if as_json {
        println!("{}", json!({"image_id": id, "elf": elf, "builder": cfg.builder}));
    } else {
        println!("image_id {id}\nelf {}", elf.display());
    }
    Ok(ExitCode::SUCCESS)
}
