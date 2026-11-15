//! `listing check` and the listing flags that need no chain, wallet or storage node.

use std::fs;
use std::path::Path;
use std::process::Command;

fn run(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_lez-registry"))
        .args(args)
        .env_remove("LEE_WALLET_HOME_DIR")
        .output()
        .unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8_lossy(&o.stdout).into(),
        String::from_utf8_lossy(&o.stderr).into(),
    )
}

fn png_of(w: u32, h: u32) -> Vec<u8> {
    let mut out = vec![];
    let mut e = png::Encoder::new(&mut out, w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let mut wr = e.write_header().unwrap();
    wr.write_image_data(&vec![200; (w * h * 4) as usize])
        .unwrap();
    wr.finish().unwrap();
    out
}

/// A folder with a valid icon and a listing file.
fn dir() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("icon.png"), png_of(128, 128)).unwrap();
    fs::write(
        d.path().join("listing.toml"),
        "icon = \"icon.png\"\ndescription_text = \"Hello\"\n[[link]]\nlabel = \"Docs\"\nurl = \"https://example.org\"\n",
    )
    .unwrap();
    d
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

#[test]
fn check_accepts_a_good_listing_from_a_file_or_a_folder() {
    let d = dir();
    for target in [d.path().join("listing.toml"), d.path().to_path_buf()] {
        let (c, out, _) = run(&["listing", "check", s(&target)]);
        assert_eq!(c, 0, "{out}");
        assert!(
            out.contains("ok: a reader will accept this listing"),
            "{out}"
        );
        assert!(out.contains("128 x 128 px"), "{out}");
    }
    let (c, out, _) = run(&["--json", "listing", "check", s(d.path())]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        (c, v["ok"].clone(), v["icon"]["side"].clone()),
        (0, true.into(), 128.into())
    );
}

#[test]
fn check_prints_every_problem_and_exits_1() {
    let d = dir();
    fs::write(d.path().join("icon.png"), png_of(100, 50)).unwrap();
    fs::write(
        d.path().join("listing.toml"),
        "icon = \"icon.png\"\n[[link]]\nlabel = \"Docs\"\nurl = \"http://example.org\"\n",
    )
    .unwrap();
    let (c, out, _) = run(&["listing", "check", s(d.path())]);
    assert_eq!(c, 1);
    assert!(
        out.contains("problem: icon is 100 x 50 pixels; it must be square"),
        "{out}"
    );
    assert!(
        out.contains("problem: link 1: a link is not a valid https URL"),
        "{out}"
    );
    assert!(out.contains("2 problems. Nothing was uploaded."), "{out}");
    let (c, out, _) = run(&["--json", "listing", "check", s(d.path())]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        (c, v["ok"].clone(), v["problems"].as_array().unwrap().len()),
        (1, false.into(), 2)
    );
}

#[test]
fn check_reads_a_manifest_file_and_refuses_an_oversize_one() {
    let d = tempfile::tempdir().unwrap();
    let ok = d.path().join("ok.json");
    fs::write(&ok, r#"{"v":1,"description":"hi"}"#).unwrap();
    let (c, out, _) = run(&["listing", "check", s(&ok)]);
    assert_eq!(c, 0, "{out}");
    assert!(out.contains("a reader will accept this manifest"), "{out}");
    let big = d.path().join("big.json");
    fs::write(&big, format!(r#"{{"v":1,"pad":"{}"}}"#, "x".repeat(17_000))).unwrap();
    let (c, out, _) = run(&["listing", "check", s(&big)]);
    assert_eq!(c, 1);
    assert!(
        out.contains("problem: manifest is over 16384 bytes"),
        "{out}"
    );
    // A missing file is an error, not a check result.
    let (c, _, e) = run(&["listing", "check", s(&d.path().join("none.json"))]);
    assert_eq!(c, 1);
    assert!(!e.is_empty());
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
fn listing_flags_conflict_and_need_each_other() {
    for args in [
        vec![
            "--listing",
            "f",
            "--listing-cid",
            "c",
            "--listing-sha256",
            "00",
        ],
        vec!["--listing-cid", "c"],
        vec!["--listing-sha256", "00"],
    ] {
        let (c, _, e) = run(&[&REG[..], &args[..]].concat());
        assert_eq!(c, 2, "{e}");
    }
    let (c, _, _) = run(&[
        "update",
        "--program",
        "11111111111111111111111111111111",
        "--author",
        "11111111111111111111111111111111",
        "--no-listing",
        "--listing",
        "f",
    ]);
    assert_eq!(c, 2);
    // --manifest still names the guest manifest: it is not the listing flag.
    let (c, out, _) = run(&["update", "--help"]);
    assert_eq!(c, 0);
    assert!(
        out.contains("--listing <FILE>")
            && out.contains("--manifest <MANIFEST>")
            && out.contains("--no-listing"),
        "{out}"
    );
}

#[test]
fn a_bad_listing_fails_before_the_wallet_or_any_upload() {
    let d = dir();
    fs::write(d.path().join("icon.png"), png_of(32, 32)).unwrap();
    let f = d.path().join("listing.toml");
    // register: the icon message, not the wallet message
    let (c, _, e) = run(&[&REG[..], &["--listing", s(&f)]].concat());
    assert_eq!(c, 1);
    assert!(
        e.contains("icon is 32 x 32 pixels; each side must be 64 to 256"),
        "{e}"
    );
    assert!(!e.contains("LEE_WALLET_HOME_DIR"), "{e}");
    // update: the same
    let (c, _, e) = run(&[
        "update",
        "--program",
        "11111111111111111111111111111111",
        "--author",
        "11111111111111111111111111111111",
        "--listing",
        s(&f),
    ]);
    assert_eq!(c, 1);
    assert!(e.contains("icon is 32 x 32 pixels"), "{e}");
    // A good listing passes the check and goes on to the wallet, which is not set here.
    fs::write(d.path().join("icon.png"), png_of(64, 64)).unwrap();
    let (c, _, e) = run(&[&REG[..], &["--listing", s(&f)]].concat());
    assert_eq!(c, 1);
    assert!(e.contains("LEE_WALLET_HOME_DIR"), "{e}");
}

#[test]
fn apply_checks_the_listing_table_before_anything_else() {
    let d = dir();
    fs::write(d.path().join("icon.png"), png_of(300, 300)).unwrap();
    let m = d.path().join("lez-registry.toml");
    fs::write(
        &m,
        "program = \"11111111111111111111111111111111\"\nname = \"n\"\nversion = \"1\"\nauthor_label = \"a\"\ndescription = \"d\"\nidl = \"missing.json\"\n[listing]\nicon = \"icon.png\"\n",
    )
    .unwrap();
    let (c, _, e) = run(&[
        "apply",
        "-f",
        s(&m),
        "--author",
        "11111111111111111111111111111111",
        "--dry-run",
    ]);
    assert_eq!(c, 1);
    assert!(e.contains("each side must be 64 to 256"), "{e}");
    assert!(!e.contains("missing.json"), "the IDL was not read yet: {e}");
}
