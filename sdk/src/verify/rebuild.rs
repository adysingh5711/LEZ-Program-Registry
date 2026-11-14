//! `rebuild`: the container build of a checkout from a `BuildConfig`. This is the one build path
//! (`scripts/build-guest.sh` calls it through `lez-registry build`): only the container output
//! gives the image id the loader computes.

use crate::error::SdkError;
use registry_core::BuildConfig;
use std::path::{Path, PathBuf};
use std::process::Command;

fn err(m: impl Into<String>) -> SdkError {
    SdkError::Build(m.into())
}

/// `RISC0_DOCKER_CONTAINER_TAG` value of a builder reference: `repo:tag` or a bare tag.
fn builder_tag(builder: &str) -> Result<&str, SdkError> {
    if builder.contains('@') {
        return Err(err("builder digests are not supported by cargo risczero, use a tag"));
    }
    builder.rsplit(':').next().filter(|t| !t.is_empty()).ok_or_else(|| err("builder is empty"))
}

/// A locked build needs a Cargo.lock that is present and current. `cargo risczero` resolves on the
/// host without `--locked` and would silently rewrite a stale lockfile, which dirties the checkout
/// and moves the image id (ADR-25). So refuse first.
fn check_lock(manifest: &Path) -> Result<(), SdkError> {
    let o = Command::new("cargo")
        .current_dir(manifest.parent().unwrap_or(Path::new(".")))
        .args(["metadata", "--locked", "--format-version", "1", "--manifest-path"])
        .arg(manifest)
        .output()
        .map_err(|e| err(format!("cargo metadata: {e}")))?;
    if o.status.success() {
        return Ok(());
    }
    Err(err(format!("Cargo.lock is missing or out of date for {}: {}", manifest.display(), String::from_utf8_lossy(&o.stderr).trim())))
}

/// Build `cfg.bin` of `cfg.manifest_path` under `src_dir` and write `<out_dir>/<bin>.bin`.
/// `out_dir` must not exist or be empty. Returns the path of the ELF.
pub fn rebuild(src_dir: &Path, cfg: &BuildConfig, out_dir: &Path) -> Result<PathBuf, SdkError> {
    let tag = builder_tag(&cfg.builder)?;
    let src = src_dir.canonicalize().map_err(|e| err(format!("{}: {e}", src_dir.display())))?;
    let manifest = src.join(&cfg.manifest_path);
    if !manifest.is_file() {
        return Err(err(format!("no manifest at {}", manifest.display())));
    }
    if out_dir.is_dir() && std::fs::read_dir(out_dir).map_err(|e| err(e.to_string()))?.next().is_some() {
        return Err(err(format!("{} is not empty", out_dir.display())));
    }
    if cfg.locked {
        check_lock(&manifest)?;
    }
    std::fs::create_dir_all(out_dir).map_err(|e| err(e.to_string()))?;
    let out = out_dir.canonicalize().map_err(|e| err(e.to_string()))?;
    let target = out.join(".target"); // fresh every call: a stale target gives a stale image id
    let mut c = Command::new("cargo");
    c.current_dir(&src).args(["risczero", "build", "--manifest-path"]).arg(&manifest);
    if !cfg.features.is_empty() {
        c.args(["--features", &cfg.features]);
    }
    c.env("CARGO_TARGET_DIR", &target).env("RISC0_DOCKER_CONTAINER_TAG", tag);
    c.stdout(std::io::stderr()); // build chatter must not mix into the caller's stdout (`build --json`)
    let st = c.status().map_err(|e| err(format!("cargo risczero: {e} (cargo-risczero and Docker are needed)")))?;
    if !st.success() {
        return Err(err(format!("cargo risczero build failed ({st})")));
    }
    let built = target.join("riscv32im-risc0-zkvm-elf/docker").join(format!("{}.bin", cfg.bin));
    let elf = out.join(format!("{}.bin", cfg.bin));
    std::fs::copy(&built, &elf).map_err(|e| err(format!("missing {}: {e}", built.display())))?;
    std::fs::remove_dir_all(&target).ok();
    Ok(elf)
}

/// Image id of an ELF as 64 lowercase hex digits (the loader's rule, via `r0vm --id`).
/// ponytail: shells out to r0vm; P3-07 replaces it with the in-process computation.
pub fn image_id(elf: &Path) -> Result<String, SdkError> {
    let o = Command::new("r0vm").args(["--id", "--elf"]).arg(elf).output().map_err(|e| err(format!("r0vm: {e}")))?;
    let id = String::from_utf8_lossy(&o.stdout).trim().to_ascii_lowercase();
    if !o.status.success() || id.len() != 64 {
        return Err(err(format!("r0vm --id failed: {}", String::from_utf8_lossy(&o.stderr).trim())));
    }
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tag_forms() {
        assert_eq!(builder_tag("risczero/risc0-guest-builder:r0.1.91.1").unwrap(), "r0.1.91.1");
        assert_eq!(builder_tag("r0.1.91.1").unwrap(), "r0.1.91.1");
        assert!(builder_tag("x@sha256:ab").is_err() && builder_tag("").is_err());
    }

    #[test]
    fn locked_needs_current_lock_and_out_must_be_empty() {
        let d = tempfile::tempdir().unwrap();
        let m = d.path().join("g/Cargo.toml");
        std::fs::create_dir_all(m.parent().unwrap().join("src")).unwrap();
        std::fs::write(&m, "[package]\nname = \"g\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n").unwrap();
        std::fs::write(m.parent().unwrap().join("src/main.rs"), "fn main() {}").unwrap();
        let cfg = BuildConfig { builder: "r0.1.91.1".into(), manifest_path: "g/Cargo.toml".into(), bin: "g".into(), features: String::new(), locked: true };
        // The out-dir check runs before anything is written or built.
        assert!(rebuild(d.path(), &cfg, d.path()).unwrap_err().to_string().contains("not empty"));
        // No lockfile: refused, and none is created behind the caller's back.
        let e = rebuild(d.path(), &cfg, &d.path().join("out")).unwrap_err().to_string();
        assert!(e.contains("Cargo.lock is missing or out of date"), "{e}");
        assert!(!m.with_file_name("Cargo.lock").exists() && !d.path().join("out").exists());
    }
}
