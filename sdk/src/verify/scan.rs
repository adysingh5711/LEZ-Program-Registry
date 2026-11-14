//! `scan`: the code that runs at build time. Build scripts and proc-macro crates execute arbitrary
//! code while the guest is built, so a verify report lists them (and the sandbox contains them).

use crate::error::SdkError;
use std::path::{Path, PathBuf};

/// Build-time code found in a source tree. Paths are relative to the tree, sorted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scan {
    /// Every build script (`build = "x.rs"`, or the `build.rs` cargo picks up by default).
    pub build_scripts: Vec<PathBuf>,
    /// Manifest of every crate with `[lib] proc-macro = true`.
    pub proc_macros: Vec<PathBuf>,
}

/// Walk `src` (vendored crates included: that is where most build scripts live) and read every `Cargo.toml`.
/// `.git` and `target` are skipped. ponytail: a `build` set through a cargo config file or a workspace-inherited
/// key is not seen; cargo accepts neither for `package.build`.
pub fn scan(src: &Path) -> Result<Scan, SdkError> {
    let mut out = Scan::default();
    walk(src, src, &mut out)?;
    out.build_scripts.sort();
    out.proc_macros.sort();
    Ok(out)
}

fn walk(root: &Path, dir: &Path, out: &mut Scan) -> Result<(), SdkError> {
    let io = |e: std::io::Error| SdkError::Build(format!("{}: {e}", dir.display()));
    for e in std::fs::read_dir(dir).map_err(io)? {
        let p = e.map_err(io)?.path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        let ty = std::fs::symlink_metadata(&p).map_err(io)?.file_type();
        if ty.is_dir() {
            if name != ".git" && name != "target" {
                walk(root, &p, out)?;
            }
        } else if ty.is_file() && name == "Cargo.toml" {
            manifest(root, dir, &p, out)?;
        }
    }
    Ok(())
}

fn manifest(root: &Path, dir: &Path, file: &Path, out: &mut Scan) -> Result<(), SdkError> {
    let rel = |p: &Path| p.strip_prefix(root).unwrap_or(p).to_path_buf();
    let text = std::fs::read_to_string(file)
        .map_err(|e| SdkError::Build(format!("{}: {e}", file.display())))?;
    let Ok(t) = text.parse::<toml::Table>() else {
        return Ok(());
    }; // not a manifest we can read: nothing to list
    if let Some(pkg) = t.get("package").and_then(|p| p.as_table()) {
        match pkg.get("build") {
            Some(toml::Value::String(s)) => out.build_scripts.push(rel(&dir.join(s))),
            Some(toml::Value::Boolean(false)) => {}
            _ if dir.join("build.rs").is_file() => {
                out.build_scripts.push(rel(&dir.join("build.rs")))
            }
            _ => {}
        }
    }
    let lib = t.get("lib").and_then(|l| l.as_table());
    if lib.is_some_and(|l| {
        l.get("proc-macro")
            .or_else(|| l.get("proc_macro"))
            .and_then(|v| v.as_bool())
            == Some(true)
    }) {
        out.proc_macros.push(rel(file));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(root: &Path, p: &str, c: &str) {
        let f = root.join(p);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, c).unwrap();
    }

    #[test]
    fn finds_build_scripts_and_proc_macros() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        put(
            r,
            "a/Cargo.toml",
            "[package]\nname=\"a\"\nversion=\"0.1.0\"\n",
        );
        put(r, "a/build.rs", "fn main(){}");
        put(
            r,
            "b/Cargo.toml",
            "[package]\nname=\"b\"\nversion=\"0.1.0\"\nbuild=\"gen.rs\"\n",
        );
        put(
            r,
            "c/Cargo.toml",
            "[package]\nname=\"c\"\nversion=\"0.1.0\"\nbuild=false\n",
        );
        put(r, "c/build.rs", "fn main(){}"); // present but disabled
        put(
            r,
            "vendor/m-1.0.0/Cargo.toml",
            "[package]\nname=\"m\"\nversion=\"1.0.0\"\n[lib]\nproc-macro = true\n",
        );
        put(
            r,
            ".git/x/Cargo.toml",
            "[package]\nname=\"x\"\nversion=\"0.1.0\"\nbuild=\"no.rs\"\n",
        );
        let s = scan(r).unwrap();
        assert_eq!(
            s.build_scripts,
            [PathBuf::from("a/build.rs"), "b/gen.rs".into()]
        );
        assert_eq!(s.proc_macros, [PathBuf::from("vendor/m-1.0.0/Cargo.toml")]);
    }
}
