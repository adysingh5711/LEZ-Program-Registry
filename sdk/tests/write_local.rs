//! Writes against the local stack. Run:
//!   scripts/lez-local.sh start && scripts/deploy.sh local
//!   WRITE_LOCAL_AUTHOR=<funded account, see `wallet account list` with balance> \
//!     cargo test -p registry_sdk --test write_local -- --ignored
//! Uses only the git-ignored wallet in .lez/local/wallet.

use registry_core::{BuildConfig, EntryFields, Kind, Patch, State, decode_record};
use registry_sdk::config::{Config, parse_id};
use registry_sdk::{
    Chain, Effect, RegisterArgs, RpcChain, SdkError, UpdateArgs, Wallet, keys_available, quote,
    register, update,
};
use std::path::Path;
use std::process::Command;

fn fields(name: &str) -> EntryFields {
    EntryFields {
        name: name.into(),
        version: "1.0.0".into(),
        author_label: "write_local".into(),
        description: "local stack test".into(),
        tags: vec!["test".into()],
        idl_cid: "zDvZRwzkTestCid".into(),
        idl_sha256: [3; 32],
        listing_cid: String::new(),
        listing_sha256: [0; 32],
        image_id: [4; 32],
        source_url: "https://example.invalid/repo".into(),
        source_commit: "abc123".into(),
        source_cid: None,
        source_sha256: None,
        build: BuildConfig {
            builder: "r0.1.91.1".into(),
            manifest_path: "Cargo.toml".into(),
            bin: "x".into(),
            features: String::new(),
            locked: true,
        },
    }
}

fn entry_revision(c: &RpcChain, cfg: &Config, program: [u8; 32]) -> Option<u32> {
    let b = c.get_actor_state(program, cfg.registry_id).unwrap()?;
    match decode_record(&b).unwrap() {
        State::Account(a) => a.canonical.map(|e| e.revision),
        _ => None,
    }
}

#[test]
#[ignore]
fn deployer_third_party_register_update_and_not_author() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let wallet_home = root.join(".lez/local/wallet");
    // SAFETY: single test in this binary, nothing else reads the environment concurrently.
    unsafe {
        std::env::set_var("LEE_WALLET_HOME_DIR", &wallet_home);
        std::env::set_var("LEE_WALLET_PASSWORD", "");
    }
    let cfg = Config::local(&root);
    assert_ne!(
        cfg.registry_id, [0; 32],
        "run scripts/deploy.sh local first"
    );
    let chain = RpcChain::new(&cfg.sequencer_url).unwrap();
    chain.check_health().unwrap();
    let a = parse_id(&std::env::var("WRITE_LOCAL_AUTHOR").expect("WRITE_LOCAL_AUTHOR")).unwrap();
    let mut w = Wallet::open(&cfg, a).unwrap();

    // Deployer register: author A and program P both sign.
    let p = w.new_account().unwrap();
    assert_eq!(
        keys_available(&w, a, p),
        registry_sdk::KeysAvailable {
            author: true,
            program: true
        }
    );
    assert!(!keys_available(&w, a, [0x55; 32]).program);
    let args = RegisterArgs {
        kind: Kind::Deployer,
        program: p,
        fields: fields("wl-deployer"),
    };
    let q = quote(&cfg, &mut w, &args).unwrap();
    println!("quote: {q:?}");
    assert!(q.cycles > 0 && q.fee > 0 && q.reserve >= q.fee && q.wire_bytes > 0);
    assert_eq!(
        register(&chain, &cfg, &mut w, &args).unwrap().effect,
        Effect::Applied
    );
    assert_eq!(entry_revision(&chain, &cfg, p), Some(0));
    // A second entry for the same slot is refused by the simulation: nothing is sent.
    assert!(matches!(
        register(&chain, &cfg, &mut w, &args),
        Err(SdkError::Tx(_))
    ));

    // Third-party register: only A signs, the program account is just declared.
    let other = w.new_account().unwrap();
    let tp = RegisterArgs {
        kind: Kind::ThirdParty,
        program: other,
        fields: fields("wl-third-party"),
    };
    assert_eq!(
        register(&chain, &cfg, &mut w, &tp).unwrap().effect,
        Effect::Applied
    );

    // Update by the author: revision goes 0 -> 1. Same for the third-party entry.
    let patch = Patch {
        description: Some("changed".into()),
        ..Patch::default()
    };
    let up = UpdateArgs {
        kind: Kind::Deployer,
        program: p,
        patch: patch.clone(),
    };
    assert_eq!(
        update(&chain, &cfg, &mut w, &up).unwrap().effect,
        Effect::Applied
    );
    assert_eq!(entry_revision(&chain, &cfg, p), Some(1));
    let tup = UpdateArgs {
        kind: Kind::ThirdParty,
        program: other,
        patch: patch.clone(),
    };
    assert_eq!(
        update(&chain, &cfg, &mut w, &tup).unwrap().effect,
        Effect::Applied
    );

    // Another funded account signing the update: the program says NotAuthor.
    let b = w.new_account().unwrap();
    let lez = std::env::var("LEZ").unwrap_or_else(|_| {
        format!(
            "{}/Dev/Hackathons/logos-works/logos-execution-zone-v0.4",
            std::env::var("HOME").unwrap_or_default()
        )
    });
    let fund = Command::new(format!("{lez}/target/release/wallet"))
        .args([
            "auth-transfer",
            "send",
            "--from",
            &format!("Public/{}", bs58::encode(a).into_string()),
            "--to",
            &format!("Public/{}", bs58::encode(b).into_string()),
            "--amount",
            "1000000000",
        ])
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert!(
        fund.status.success(),
        "{}",
        String::from_utf8_lossy(&fund.stderr)
    );
    drop(w);
    let mut wb = Wallet::open(&cfg, b).unwrap();
    let bad = UpdateArgs {
        kind: Kind::Deployer,
        program: p,
        patch,
    };
    let err = update(&chain, &cfg, &mut wb, &bad).unwrap_err();
    assert_eq!(
        err,
        SdkError::Tx("only the entry's author can apply this".into())
    );
    assert_eq!(entry_revision(&chain, &cfg, p), Some(1));
}
