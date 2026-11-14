use std::process::Command;

fn run(xdg: &std::path::Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_lez-registry"))
        .args(args)
        .env("XDG_CONFIG_HOME", xdg)
        .output()
        .unwrap()
}

fn show(xdg: &std::path::Path) -> serde_json::Value {
    let o = run(xdg, &["config", "show", "--json"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}

#[test]
fn show_json_has_config_trusted_and_disclosures() {
    let d = tempfile::tempdir().unwrap();
    let j = show(d.path());
    assert_eq!(j["config"]["allow_git"], false);
    assert_eq!(j["trusted_publishers"], serde_json::json!([]));
    assert_eq!(j["disclosures"].as_array().unwrap().len(), 3);
    assert!(
        !d.path().join("lez-registry/config.toml").exists(),
        "show must not write"
    );
}

#[test]
fn set_trust_untrust_persist() {
    let d = tempfile::tempdir().unwrap();
    let id = "11111111111111111111111111111111"; // 32 zero bytes
    assert!(
        run(d.path(), &["config", "set", "allow_git", "true"])
            .status
            .success()
    );
    assert!(run(d.path(), &["config", "trust", id]).status.success());
    let j = show(d.path());
    assert_eq!(j["config"]["allow_git"], true);
    assert_eq!(j["trusted_publishers"], serde_json::json!([id]));
    assert!(run(d.path(), &["config", "untrust", id]).status.success());
    assert_eq!(show(d.path())["trusted_publishers"], serde_json::json!([]));
    assert!(
        !run(d.path(), &["config", "set", "bogus", "1"])
            .status
            .success()
    );
    assert!(!run(d.path(), &["config", "trust", "bad"]).status.success());
}

#[test]
fn verify_needs_a_valid_program_id() {
    let d = tempfile::tempdir().unwrap();
    assert!(!run(d.path(), &["verify"]).status.success());
    let o = run(d.path(), &["verify", "not-an-id"]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("not a 32-byte base58 id"));
}
