//! Argument rules of `register` and `update` that need no chain.

use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_lez-registry"))
        .args(args)
        .env_remove("LEE_WALLET_HOME_DIR")
        .output()
        .unwrap()
}

fn code(args: &[&str]) -> (i32, String) {
    let o = run(args);
    (
        o.status.code().unwrap(),
        String::from_utf8_lossy(&o.stderr).into(),
    )
}

const REG: [&str; 14] = [
    "register",
    "--program",
    "11111111111111111111111111111111",
    "--author",
    "11111111111111111111111111111111",
    "--name",
    "n",
    "--version",
    "1",
    "--description",
    "d",
    "--author-label",
    "me",
    "--dry-run",
];

#[test]
fn idl_file_and_cid_conflict_and_cid_needs_hash() {
    let mut a = REG.to_vec();
    a.extend(["--idl", "x.json", "--idl-cid", "z", "--idl-sha256", "00"]);
    assert_eq!(code(&a).0, 2, "clap usage error");
    let mut a = REG.to_vec();
    a.extend(["--idl-cid", "z"]);
    assert_eq!(code(&a).0, 2);
}

#[test]
fn bad_id_and_missing_wallet_are_plain_errors() {
    let mut a = REG.to_vec();
    a[2] = "program";
    a[3] = "--author";
    let (c, e) = code(
        &[
            &["register", "--program", "not-an-id", "--author", "x"][..],
            &REG[5..],
        ]
        .concat(),
    );
    assert_eq!((c, e.contains("not a 32-byte base58 id")), (1, true));
    // wallet folder unset: the SDK refuses instead of falling back to the home folder
    let (c, e) = code(&REG);
    assert_eq!(c, 1);
    assert!(e.contains("LEE_WALLET_HOME_DIR"), "{e}");
}

#[test]
fn update_help_lists_dry_run() {
    let o = run(&["update", "--help"]);
    assert!(String::from_utf8_lossy(&o.stdout).contains("--dry-run"));
}
