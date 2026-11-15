//! Program id in, metadata and IDL out. See docs/sdk.md.
//!
//! cargo run -p registry_sdk --example resolve -- [--sequencer URL] [--storage DIR] [--registry ID] <PROGRAM>
//! cargo run -p registry_sdk --features test-util --example resolve -- --demo   (no network)

use registry_sdk::config::{Id, config_path, parse_id};
use registry_sdk::{
    Blobs, Chain, Config, CtlBlobs, IdlStatus, RpcChain, freshness_name, kind_name, resolve,
};
use std::path::Path;
use std::process::ExitCode;

/// The lines for one program. Pure, so the demo test can check them.
fn describe(
    chain: &impl Chain,
    blobs: Option<&dyn Blobs>,
    cfg: &Config,
    p: Id,
) -> Result<Vec<String>, String> {
    let r = resolve(chain, blobs, cfg, p).map_err(|e| e.to_string())?;
    let Some(e) = &r.entry else {
        return Ok(vec![format!(
            "not registered (freshness: {})",
            freshness_name(r.freshness)
        )]);
    };
    let mut out = vec![
        format!("name: {}", e.name),
        format!("version: {}", e.version),
        format!("kind: {}", kind_name(e.kind)),
        format!("freshness: {}", freshness_name(r.freshness)),
    ];
    out.push(match &r.idl {
        IdlStatus::Available(json) => format!("IDL: {json}"),
        IdlStatus::Unresolvable(why) => format!("IDL unavailable ({why})"),
        IdlStatus::HashMismatch => {
            "IDL unavailable (content does not match the on-chain SHA-256)".into()
        }
        IdlStatus::ParseError(why) => format!("IDL unavailable ({why})"),
        IdlStatus::NotConfigured => "IDL unavailable (no storage client configured)".into(),
    });
    Ok(out)
}

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(lines) => {
            lines.iter().for_each(|l| println!("{l}"));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Vec<String>) -> Result<Vec<String>, String> {
    // 1. Config: the file if there is one, else the local stack under the current directory.
    let mut cfg = match config_path().filter(|p| p.exists()) {
        Some(p) => Config::load(&p).map_err(|e| format!("{}: {e}", p.display()))?,
        None => Config::local(Path::new(".")),
    };
    let (mut program, mut demo) = (None, false);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let mut value = |flag: &str| it.next().ok_or(format!("{flag} needs a value"));
        match a.as_str() {
            "--sequencer" => cfg.sequencer_url = value("--sequencer")?,
            "--storage" => cfg.storage_ctl_dir = Some(value("--storage")?),
            "--registry" => {
                let t = value("--registry")?;
                cfg.registry_id = parse_id(&t).ok_or(format!("not a 32-byte base58 id: {t}"))?;
            }
            "--demo" => demo = true,
            _ => program = Some(parse_id(&a).ok_or(format!("not a 32-byte base58 id: {a}"))?),
        }
    }
    if demo {
        return demo::run();
    }
    let program = program
        .ok_or("usage: resolve [--sequencer URL] [--storage DIR] [--registry ID] <PROGRAM>")?;
    // 2. Chain and storage clients.
    let chain = RpcChain::new(&cfg.sequencer_url).map_err(|e| e.to_string())?;
    let blobs = CtlBlobs::new(&cfg);
    // 3. Resolve and print.
    describe(&chain, Some(&blobs), &cfg, program)
}

#[cfg(feature = "test-util")]
mod demo {
    use super::*;
    use registry_core::{
        AccountId, AccountRecord, BuildConfig, Entry, Kind, LAYOUT, State, encode_record,
    };
    use registry_sdk::chain::MemChain;
    use registry_sdk::loader::LOADER_ID;
    use registry_sdk::{MemBlobs, publish_idl};

    const P: Id = [5; 32];
    const IMAGE: [u8; 32] = [2; 32];

    /// A program, its entry and its IDL, all in memory.
    pub fn run() -> Result<Vec<String>, String> {
        let cfg = Config {
            registry_id: [9; 32],
            ..Config::default()
        };
        let blobs = MemBlobs::default();
        let (idl_cid, idl_sha256) = publish_idl(&blobs, br#"{"name":"counter","instructions":[]}"#)
            .map_err(|e| e.to_string())?;
        let entry = Entry {
            layout: LAYOUT,
            kind: Kind::Deployer,
            program: AccountId(P),
            image_id: IMAGE,
            author: AccountId([6; 32]),
            name: "counter".into(),
            version: "1.0.0".into(),
            author_label: "demo".into(),
            description: "A counter.".into(),
            tags: vec![],
            idl_cid,
            idl_sha256,
            listing_cid: String::new(),
            listing_sha256: [0; 32],
            source_url: String::new(),
            source_commit: String::new(),
            source_cid: None,
            source_sha256: None,
            build: BuildConfig {
                builder: String::new(),
                manifest_path: String::new(),
                bin: String::new(),
                features: String::new(),
                locked: true,
            },
            registered_at_ms: 1,
            updated_at_ms: 1,
            revision: 0,
            seq: 0,
            prev_global: None,
            prev_by_author: None,
            prev_third_party: None,
        };
        let record = AccountRecord {
            layout: LAYOUT,
            canonical: Some(entry),
            tp_head: None,
            tp_count: 0,
            author_head: None,
            author_count: 0,
        };
        let chain = MemChain::default();
        chain.set_state(P, cfg.registry_id, encode_record(&State::Account(record)));
        // Loader header: tag 0, image id, first segment, immutable flag.
        let header = [&[0u8][..], &IMAGE, &[1; 32], &[1]].concat();
        chain.set_state(P, LOADER_ID, header);
        describe(&chain, Some(&blobs), &cfg, P)
    }

    #[test]
    fn demo_resolves_fresh_with_idl() {
        let out = run().unwrap();
        assert_eq!(
            out[..4],
            [
                "name: counter",
                "version: 1.0.0",
                "kind: deployer",
                "freshness: fresh"
            ]
        );
        assert!(out[4].starts_with("IDL: {"), "{}", out[4]);
    }
}

#[cfg(not(feature = "test-util"))]
mod demo {
    pub fn run() -> Result<Vec<String>, String> {
        Err("--demo needs: --features test-util".into())
    }
}
