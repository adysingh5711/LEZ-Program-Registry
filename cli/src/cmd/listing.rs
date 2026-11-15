//! `listing check | push | get`: check a listing source offline, publish it, or fetch the one an entry names.

use super::{id_arg, load_config, plain, source_json, source_text};
use crate::Network;
use clap::Subcommand;
use registry_core::Kind;
use registry_sdk::listing::{
    ICON_MAX_SIDE, ICON_MIN_SIDE, Icon, MANIFEST_MAX, icon_png, store_icon,
};
use registry_sdk::{
    CtlBlobs, ListingManifest, ListingSource, RpcChain, check_listing, check_manifest,
    fetch_listing, find_entry, publish_listing, resolve_or_cache,
};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Subcommand)]
pub enum Action {
    /// Check a listing source (file or folder) or a manifest JSON file. Offline. Exit 1 on a problem
    Check { file: PathBuf },
    /// Check, upload the files and the manifest to Logos Storage, and print the CID and SHA-256
    Push { file: PathBuf },
    /// Fetch the listing an entry names, check it against the on-chain hash, and show it
    Get {
        /// Program account (base58)
        program: String,
        /// Show the third-party entry written by this account (default: the deployer entry)
        #[arg(long)]
        author: Option<String>,
        /// Write the checked icon into this folder, as <manifest sha256>.png
        #[arg(short = 'o', long, value_name = "DIR")]
        output: Option<PathBuf>,
    },
}

/// The problems of a failed check, one per line, without the label.
fn problems(e: registry_sdk::SdkError) -> Vec<String> {
    plain(e)
        .lines()
        .map(|l| l.strip_prefix("listing: ").unwrap_or(l).to_string())
        .collect()
}

fn failed(ps: &[String], as_json: bool) -> ExitCode {
    if as_json {
        println!("{}", json!({"ok": false, "problems": ps}));
    } else {
        for p in ps {
            println!("problem: {p}");
        }
        println!(
            "{} problem{}. Nothing was uploaded.",
            ps.len(),
            if ps.len() == 1 { "" } else { "s" }
        );
    }
    ExitCode::from(1)
}

fn check(file: PathBuf, as_json: bool) -> Result<ExitCode, String> {
    let is_manifest = !file.is_dir()
        && std::fs::read(&file)
            .map_err(|e| format!("{}: {e}", file.display()))?
            .trim_ascii_start()
            .first()
            == Some(&b'{');
    if is_manifest {
        let bytes = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        return Ok(match check_manifest(&bytes) {
            Err(e) => failed(&problems(e), as_json),
            Ok(m) => {
                summary_manifest(&m, bytes.len(), as_json);
                ExitCode::SUCCESS
            }
        });
    }
    let (src, base) = match ListingSource::load(&file) {
        Ok(x) => x,
        Err(e) => return Ok(failed(&problems(e), as_json)),
    };
    Ok(match check_listing(&src, &base) {
        Err(e) => failed(&problems(e), as_json),
        Ok(c) => {
            if as_json {
                let shots: Vec<_> = c
                    .screenshots
                    .iter()
                    .map(|s| json!({"width": s.0, "height": s.1, "bytes": s.2}))
                    .collect();
                println!(
                    "{}",
                    json!({"ok": true, "icon": c.icon.map(|i| json!({"side": i.0, "bytes": i.1})),
                           "description_bytes": c.description_bytes, "links": c.links, "screenshots": shots,
                           "manifest_max_bytes": c.manifest_max_bytes})
                );
            } else {
                println!("ok: a reader will accept this listing");
                match c.icon {
                    Some((side, n)) => println!("icon         {side} x {side} px, {n} bytes"),
                    None => println!("icon         none"),
                }
                println!("description  {} bytes", c.description_bytes);
                println!("links        {}", c.links);
                println!("screenshots  {}", c.screenshots.len());
                println!(
                    "manifest     at most {} bytes of {MANIFEST_MAX}",
                    c.manifest_max_bytes
                );
            }
            ExitCode::SUCCESS
        }
    })
}

fn summary_manifest(m: &ListingManifest, bytes: usize, as_json: bool) {
    if as_json {
        println!(
            "{}",
            json!({"ok": true, "manifest_bytes": bytes, "icon": m.icon.is_some(), "links": m.links.len(), "screenshots": m.screenshots.len()})
        );
    } else {
        println!("ok: a reader will accept this manifest ({bytes} bytes of {MANIFEST_MAX})");
        println!(
            "icon {}, {} links, {} screenshots. The files it names are not fetched here.",
            if m.icon.is_some() { "named" } else { "none" },
            m.links.len(),
            m.screenshots.len()
        );
    }
}

pub fn run(a: Action, network: Network, as_json: bool) -> Result<ExitCode, String> {
    match a {
        Action::Check { file } => check(file, as_json),
        Action::Push { file } => {
            let cfg = load_config(network)?;
            let (src, base) = ListingSource::load(&file).map_err(plain)?;
            let (cid, sha) = publish_listing(&CtlBlobs::new(&cfg), &src, &base).map_err(plain)?;
            let sha = hex::encode(sha);
            if as_json {
                println!("{}", json!({"cid": cid, "sha256": sha}));
            } else {
                println!("cid     {cid}\nsha256  {sha}");
            }
            Ok(ExitCode::SUCCESS)
        }
        Action::Get {
            program,
            author,
            output,
        } => get(&program, author, output, network, as_json),
    }
}

fn get(
    program: &str,
    author: Option<String>,
    output: Option<PathBuf>,
    network: Network,
    as_json: bool,
) -> Result<ExitCode, String> {
    let cfg = load_config(network)?;
    let id = id_arg(program)?;
    let chain = RpcChain::new(&cfg.sequencer_url).map_err(|e| e.to_string())?;
    let (entry, src) = match &author {
        Some(a) => (
            find_entry(&chain, &cfg, Kind::ThirdParty, id, id_arg(a)?)
                .map_err(|e| e.to_string())?,
            registry_sdk::Source::Live,
        ),
        None => {
            let (r, s) = resolve_or_cache(&chain, None, &cfg, id).map_err(|e| e.to_string())?;
            (r.entry, s)
        }
    };
    let e = entry.ok_or_else(|| format!("{program} is not registered"))?;
    let (cid, sha) = (e.listing_cid.clone(), e.listing_sha256);
    let sha_hex = hex::encode(sha);
    let out = |status: &str, reason: &str, extra: Value| {
        if as_json {
            let mut v = json!({"program": program, "status": status, "reason": reason, "cid": cid,
                               "sha256": sha_hex, "source": source_json(src)});
            if let (Some(o), Some(x)) = (v.as_object_mut(), extra.as_object()) {
                o.extend(x.clone());
            }
            println!("{v}");
        } else if !reason.is_empty() {
            println!("listing {status}: {reason}");
        }
    };
    if cid.is_empty() {
        out("none", "this entry has no listing", json!({}));
        if !as_json {
            println!("(source: {})", source_text(src));
        }
        return Ok(ExitCode::from(1));
    }
    let l = match fetch_listing(Some(&CtlBlobs::new(&cfg)), &cid, &sha) {
        Ok(Some(l)) => l,
        Ok(None) => unreachable!("the pointer is not empty"),
        Err(f) => {
            out(f.code(), f.sentence(), json!({}));
            return Ok(ExitCode::from(1));
        }
    };
    // The raw icon is hash-checked but not safe to show. Only the file our encoder writes is.
    let (icon_status, icon_reason, icon_path, side) = match &l.icon {
        Icon::None => ("none", "", None, None),
        Icon::Failed(f) => (f.code(), f.icon_sentence(), None, None),
        Icon::Verified(raw) => match &output {
            Some(dir) => match store_icon(dir, &sha, raw) {
                Ok(p) => ("ok", "", Some(p), None),
                Err(f) => (f.code(), f.icon_sentence(), None, None),
            },
            None => match icon_png(raw, ICON_MIN_SIDE, ICON_MAX_SIDE) {
                // The side is in the IHDR bytes that `icon_png` just accepted.
                Ok(_) => (
                    "ok",
                    "",
                    None,
                    Some(u32::from_be_bytes(raw[16..20].try_into().unwrap())),
                ),
                Err(f) => (f.code(), f.icon_sentence(), None, None),
            },
        },
    };
    let m = &l.manifest;
    if as_json {
        let links: Vec<_> = m
            .links
            .iter()
            .map(|k| json!({"label": k.label, "url": k.url, "host": k.host()}))
            .collect();
        out(
            "available",
            "",
            json!({"verified": true, "icon": {"status": icon_status, "reason": icon_reason,
                   "path": icon_path.as_ref().map(|p| p.display().to_string()), "side": side},
                   "description": m.description, "links": links, "screenshots": m.screenshots.len()}),
        );
        return Ok(ExitCode::SUCCESS);
    }
    println!("listing      available");
    println!("sha256       {sha_hex} (matches the entry)");
    match (&icon_path, side) {
        (Some(p), _) => println!("icon         ok, written to {}", p.display()),
        (None, Some(s)) => println!("icon         ok, {s} x {s} px"),
        _ if icon_status == "none" => println!("icon         none"),
        _ => println!("icon         {icon_status}: {icon_reason}"),
    }
    if let Some(d) = &m.description {
        println!("description");
        for line in d.lines() {
            println!("  {line}");
        }
    }
    for k in &m.links {
        println!("link         {}  {}  ({})", k.label, k.url, k.host());
    }
    println!("screenshots  {}", m.screenshots.len());
    println!("source       {}", source_text(src));
    println!(
        "Verified means these bytes match the hash on the entry. It does not show whose logo or text this is."
    );
    Ok(ExitCode::SUCCESS)
}
