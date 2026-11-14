//! `archive`: a source tarball of one commit that also holds the guest's vendored dependencies, so a
//! verifier can rebuild with the network off. `git archive` of the commit, plus `cargo vendor` of the
//! guest manifest (ADR-25: the guest has its own Cargo.lock, so only guest dependencies are vendored),
//! plus a `.cargo/config.toml` that points cargo at `vendor/`. The image id embeds the source path of
//! every dependency in its panic messages, and a vendored crate sits at `/src/vendor/<name>-<ver>`
//! instead of under `/root/.cargo`. So the config also names a rustc wrapper that remaps each vendored
//! path to the path the normal (network) build compiles it from; the offline image id then equals the
//! online one. The bytes are a pure function of the
//! commit and the lockfile: sorted paths, one mtime (the commit's), no owners, two file modes.

use crate::error::SdkError;
use registry_core::BuildConfig;
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;
use std::process::Command;
use tar::{Archive, EntryType};

fn err(m: impl Into<String>) -> SdkError {
    SdkError::Build(m.into())
}

/// One archive member: a regular file (content) or a symlink (target).
enum Item {
    File { exec: bool, data: Vec<u8> },
    Link(String),
}

fn run(c: &mut Command, what: &str) -> Result<Vec<u8>, SdkError> {
    let o = c.output().map_err(|e| err(format!("{what}: {e}")))?;
    if o.status.success() {
        return Ok(o.stdout);
    }
    Err(err(format!(
        "{what} failed: {}",
        String::from_utf8_lossy(&o.stderr).trim()
    )))
}

/// Where the wrapper script and the config sit, relative to the archive root. The config path is
/// resolved against the root, so it works in the container (`/src`) and on the host alike.
const WRAPPER: &str = ".cargo/rustc-remap.sh";

/// The wrapper: rustc with one `--remap-path-prefix` per dependency that is not a path dependency.
/// The original path is the host's cargo cache path of the crate (from `cargo metadata`) moved under
/// the container's `/root/.cargo`. ponytail: assumes the builder's cargo home is /root/.cargo (true for
/// the risc0 builder image) and the host cargo hashes the registry and git directories like the container's.
fn remap_script(tree: &Path, cfg: &BuildConfig) -> Result<Vec<u8>, SdkError> {
    let meta = run(
        Command::new("cargo").current_dir(tree).args([
            "metadata",
            "--locked",
            "--format-version",
            "1",
            "--manifest-path",
            &cfg.manifest_path,
        ]),
        "cargo metadata",
    )?;
    let meta: Value = serde_json::from_slice(&meta).map_err(|e| err(e.to_string()))?;
    let mut rules = BTreeMap::new(); // sorted: deterministic
    for p in meta["packages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| !p["source"].is_null())
    {
        let manifest = p["manifest_path"].as_str().unwrap_or_default();
        let dir = manifest.strip_suffix("/Cargo.toml").unwrap_or(manifest);
        let Some(at) = dir
            .find("/registry/src/")
            .or_else(|| dir.find("/git/checkouts/"))
        else {
            continue;
        };
        let (name, ver) = (
            p["name"].as_str().unwrap_or_default(),
            p["version"].as_str().unwrap_or_default(),
        );
        rules.insert(
            format!("/src/vendor/{name}-{ver}"),
            format!("/root/.cargo{}", &dir[at..]),
        );
    }
    let mut s = String::from("#!/bin/sh\nexec \"$@\"");
    for (from, to) in rules {
        s.push_str(&format!(" '--remap-path-prefix={from}={to}'"));
    }
    s.push('\n');
    Ok(s.into_bytes())
}

fn collect(tar: impl Read, items: &mut BTreeMap<String, Item>) -> Result<(), SdkError> {
    for e in Archive::new(tar)
        .entries()
        .map_err(|e| err(e.to_string()))?
    {
        let mut e = e.map_err(|e| err(e.to_string()))?;
        let path = e
            .path()
            .map_err(|e| err(e.to_string()))?
            .to_string_lossy()
            .into_owned();
        let item = match e.header().entry_type() {
            EntryType::Regular => {
                let exec = e.header().mode().map_err(|e| err(e.to_string()))? & 0o100 != 0;
                let mut data = vec![];
                e.read_to_end(&mut data).map_err(|e| err(e.to_string()))?;
                Item::File { exec, data }
            }
            EntryType::Symlink => Item::Link(
                e.link_name()
                    .map_err(|e| err(e.to_string()))?
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            ),
            _ => continue, // directories are implied by file paths; git's global pax header carries only the commit id
        };
        items.insert(path, item);
    }
    Ok(())
}

fn walk(root: &Path, dir: &Path, items: &mut BTreeMap<String, Item>) -> Result<(), SdkError> {
    for e in std::fs::read_dir(dir).map_err(|e| err(e.to_string()))? {
        let p = e.map_err(|e| err(e.to_string()))?.path();
        let rel = p
            .strip_prefix(root)
            .map_err(|e| err(e.to_string()))?
            .to_string_lossy()
            .replace('\\', "/");
        let md = std::fs::symlink_metadata(&p).map_err(|e| err(e.to_string()))?;
        if md.is_dir() {
            walk(root, &p, items)?;
        } else if md.is_symlink() {
            let t = std::fs::read_link(&p).map_err(|e| err(e.to_string()))?;
            items.insert(rel, Item::Link(t.to_string_lossy().into_owned()));
        } else {
            let exec = std::os::unix::fs::PermissionsExt::mode(&md.permissions()) & 0o100 != 0;
            items.insert(
                rel,
                Item::File {
                    exec,
                    data: std::fs::read(&p).map_err(|e| err(e.to_string()))?,
                },
            );
        }
    }
    Ok(())
}

/// Tar of `commit` of the checkout at `src_dir`, with `vendor/` and `.cargo/config.toml` added for
/// the dependencies of `cfg.manifest_path`. Refuses a commit that already has either path.
pub fn archive(src_dir: &Path, commit: &str, cfg: &BuildConfig) -> Result<Vec<u8>, SdkError> {
    let git = |args: &[&str]| run(Command::new("git").arg("-C").arg(src_dir).args(args), "git");
    let sha = String::from_utf8_lossy(&git(&[
        "rev-parse",
        "--verify",
        &format!("{commit}^{{commit}}"),
    ])?)
    .trim()
    .to_string();
    let time: u64 = String::from_utf8_lossy(&git(&["show", "-s", "--format=%ct", &sha])?)
        .trim()
        .parse()
        .map_err(|_| err("bad commit time"))?;
    let tree = git(&["archive", "--format=tar", &sha])?;

    let mut items = BTreeMap::new();
    collect(tree.as_slice(), &mut items)?;
    if items
        .keys()
        .any(|k| k == ".cargo/config.toml" || k == ".cargo/config" || k.starts_with("vendor/"))
    {
        return Err(err("the commit already has vendor/ or .cargo/config.toml"));
    }
    let tmp = tempfile::tempdir().map_err(|e| err(e.to_string()))?;
    Archive::new(tree.as_slice())
        .unpack(tmp.path())
        .map_err(|e| err(e.to_string()))?;
    // cargo prints the matching source-replacement config on stdout; cwd is the tree so `directory` stays relative.
    let conf = run(
        Command::new("cargo").current_dir(tmp.path()).args([
            "vendor",
            "--locked",
            "--versioned-dirs",
            "--manifest-path",
            &cfg.manifest_path,
            "vendor",
        ]),
        "cargo vendor",
    )?;
    let wrapper = remap_script(tmp.path(), cfg)?;
    let vendor = tmp.path().join("vendor"); // absent when the guest has no dependencies
    if vendor.is_dir() {
        walk(tmp.path(), &vendor, &mut items)?;
    }
    items.insert(
        WRAPPER.into(),
        Item::File {
            exec: true,
            data: wrapper,
        },
    );
    let mut conf = conf;
    conf.extend_from_slice(format!("\n[build]\nrustc-wrapper = \"./{WRAPPER}\"\n").as_bytes());
    items.insert(
        ".cargo/config.toml".into(),
        Item::File {
            exec: false,
            data: conf,
        },
    );

    let mut b = tar::Builder::new(vec![]);
    for (path, item) in &items {
        let mut h = tar::Header::new_gnu();
        h.set_mtime(time);
        match item {
            Item::File { exec, data } => {
                h.set_size(data.len() as u64);
                h.set_mode(if *exec { 0o755 } else { 0o644 });
                b.append_data(&mut h, path, data.as_slice())
            }
            Item::Link(target) => {
                h.set_entry_type(EntryType::Symlink);
                h.set_size(0);
                h.set_mode(0o777);
                b.append_link(&mut h, path, target)
            }
        }
        .map_err(|e| err(e.to_string()))?;
    }
    b.into_inner().map_err(|e| err(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn git(d: &Path, a: &[&str]) {
        let ok = Command::new("git")
            .current_dir(d)
            .args(a)
            .env("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z")
            .env("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z")
            .status()
            .unwrap()
            .success();
        assert!(ok, "git {a:?}");
    }

    fn cfg(manifest: &str) -> BuildConfig {
        BuildConfig {
            builder: "r0.1.91.1".into(),
            manifest_path: manifest.into(),
            bin: "g".into(),
            features: String::new(),
            locked: true,
        }
    }

    #[test]
    fn deterministic_and_adds_vendor_config() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path();
        std::fs::create_dir_all(p.join("g/src")).unwrap();
        std::fs::write(
            p.join("g/Cargo.toml"),
            "[package]\nname = \"g\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n",
        )
        .unwrap();
        std::fs::write(p.join("g/src/main.rs"), "fn main() {}").unwrap();
        std::fs::write(p.join("g/Cargo.lock"), "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"g\"\nversion = \"0.1.0\"\n").unwrap();
        std::fs::write(p.join("untracked"), "x").unwrap();
        for a in [
            &["init", "-q"][..],
            &["add", "g"],
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-qm",
                "c",
            ],
        ] {
            git(p, a);
        }
        let a = archive(p, "HEAD", &cfg("g/Cargo.toml")).unwrap();
        assert_eq!(a, archive(p, "HEAD", &cfg("g/Cargo.toml")).unwrap());
        let mut names = vec![];
        for e in Archive::new(a.as_slice()).entries().unwrap() {
            let e = e.unwrap();
            assert_eq!(e.header().mtime().unwrap(), 1767225600);
            names.push(e.path().unwrap().to_string_lossy().into_owned());
        }
        assert_eq!(
            names,
            [
                ".cargo/config.toml",
                ".cargo/rustc-remap.sh",
                "g/Cargo.lock",
                "g/Cargo.toml",
                "g/src/main.rs"
            ]
        ); // sorted, no untracked file
        let e = archive(p, "HEAD", &cfg("g/missing.toml"))
            .unwrap_err()
            .to_string();
        assert!(e.contains("cargo vendor failed"), "{e}");
    }

    /// Rebuilds the registry guest from an archive of HEAD with the container's network off.
    /// Needs Docker, the builder image and a cached `cargo vendor` of the guest (network on the first run).
    #[test]
    #[ignore = "needs Docker and the builder image"]
    fn archive_rebuilds_offline() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let cfg = cfg_for_registry();
        let a = archive(&repo, "HEAD", &cfg).unwrap();
        assert_eq!(
            a,
            archive(&repo, "HEAD", &cfg).unwrap(),
            "two archives differ"
        );
        let d = tempfile::tempdir().unwrap();
        let src = d.path().join("src");
        Archive::new(a.as_slice()).unpack(&src).unwrap();
        // The tree has vendor/, so rebuild() runs the container with the network off (see rebuild.rs).
        let elf = crate::verify::rebuild(&src, &cfg, &d.path().join("out")).unwrap();
        let id = hex::encode(
            crate::verify::image_id(
                crate::verify::user_elf(&std::fs::read(&elf).unwrap()).unwrap(),
            )
            .unwrap(),
        );
        let want = std::fs::read_to_string(repo.join("artifacts/image_id.txt")).unwrap();
        assert_eq!(id, want.trim());
    }

    fn cfg_for_registry() -> BuildConfig {
        BuildConfig {
            bin: "registry".into(),
            ..cfg("program/methods/guest/Cargo.toml")
        }
    }
}
