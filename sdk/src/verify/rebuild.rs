//! `rebuild`: the container build of a checkout from a `BuildConfig`. This is the one build path
//! (`scripts/build-guest.sh` calls it through `lez-registry build`): only the container output
//! gives the image id the loader computes.

use crate::disclosure::announce;
use crate::error::SdkError;
use registry_core::BuildConfig;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Limits and permissions of the build container. The default is the verifier's: no network,
/// no image pull, 8 GiB, 4 CPUs.
#[derive(Debug, Clone)]
pub struct Sandbox {
    /// Network for the build, honoured only when the tree has no `vendor/` (a vendored tree never needs it).
    pub allow_crates_io: bool,
    /// Let docker pull the builder image when it is not local.
    pub allow_image_pull: bool,
    /// `docker load` this builder tarball first (`--builder-local`).
    pub builder_tar: Option<PathBuf>,
    pub memory: String,
    pub cpus: u32,
    /// Write the build output (stdout and stderr) to this file instead of the caller's stderr.
    pub log: Option<PathBuf>,
}

impl Default for Sandbox {
    fn default() -> Self {
        Self {
            allow_crates_io: false,
            allow_image_pull: false,
            builder_tar: None,
            memory: "8g".into(),
            cpus: 4,
            log: None,
        }
    }
}

fn err(m: impl Into<String>) -> SdkError {
    SdkError::Build(m.into())
}

/// `RISC0_DOCKER_CONTAINER_TAG` value of a builder reference: `repo:tag` or a bare tag.
fn builder_tag(builder: &str) -> Result<&str, SdkError> {
    if builder.contains('@') {
        return Err(err(
            "builder digests are not supported by cargo risczero, use a tag",
        ));
    }
    builder
        .rsplit(':')
        .next()
        .filter(|t| !t.is_empty())
        .ok_or_else(|| err("builder is empty"))
}

/// A locked build needs a Cargo.lock that is present and current. `cargo risczero` resolves on the
/// host without `--locked` and would silently rewrite a stale lockfile, which dirties the checkout
/// and moves the image id (ADR-25). So refuse first.
fn check_lock(manifest: &Path) -> Result<(), SdkError> {
    let o = Command::new("cargo")
        .current_dir(manifest.parent().unwrap_or(Path::new(".")))
        .args([
            "metadata",
            "--locked",
            "--format-version",
            "1",
            "--manifest-path",
        ])
        .arg(manifest)
        .output()
        .map_err(|e| err(format!("cargo metadata: {e}")))?;
    if o.status.success() {
        return Ok(());
    }
    Err(err(format!(
        "Cargo.lock is missing or out of date for {}: {}",
        manifest.display(),
        String::from_utf8_lossy(&o.stderr).trim()
    )))
}

/// The real `docker` binary on PATH.
fn find_docker() -> Result<PathBuf, SdkError> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .map(|d| d.join("docker"))
        .find(|p| p.is_file())
        .ok_or_else(|| err("docker not found on PATH"))
}

fn docker_ok(args: &[&str]) -> bool {
    Command::new("docker")
        .args(args)
        .output()
        .is_ok_and(|o| o.status.success())
}

/// A `docker` stand-in that `cargo risczero` finds first on its PATH. cargo-risczero runs `docker build`
/// itself and offers no hook, so every `build` gets the sandbox flags here. Only the build is wrapped:
/// the context is a copy of the source, so the host tree is never written, and each RUN step is an
/// ephemeral container. ponytail: `--read-only`, `--user` and `--pids-limit` are `docker run` flags and
/// `docker build` has none of them; a plain `docker run` would drop cargo-risczero's exact build recipe
/// and so the image id. Revisit if the risc0 builder gets a run mode.
fn shim(dir: &Path, docker: &Path, flags: &[String]) -> Result<(), SdkError> {
    use std::os::unix::fs::PermissionsExt;
    let q = |s: &str| format!("'{}'", s.replace('\'', "'\\''"));
    let flags: Vec<String> = flags.iter().map(|f| q(f)).collect();
    let body = format!(
        "#!/bin/sh\nif [ \"$1\" = build ]; then shift; exec {} build {} \"$@\"; fi\nexec {} \"$@\"\n",
        q(&docker.to_string_lossy()),
        flags.join(" "),
        q(&docker.to_string_lossy())
    );
    let p = dir.join("docker");
    std::fs::write(&p, body).map_err(|e| err(e.to_string()))?;
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755))
        .map_err(|e| err(e.to_string()))
}

/// [`rebuild_with`] under the default (strictest) sandbox.
pub fn rebuild(src_dir: &Path, cfg: &BuildConfig, out_dir: &Path) -> Result<PathBuf, SdkError> {
    rebuild_with(src_dir, cfg, out_dir, &Sandbox::default())
}

/// Build `cfg.bin` of `cfg.manifest_path` under `src_dir` and write `<out_dir>/<bin>.bin`, inside the
/// sandbox of `sb`. `out_dir` must not exist or be empty. Returns the path of the ELF.
pub fn rebuild_with(
    src_dir: &Path,
    cfg: &BuildConfig,
    out_dir: &Path,
    sb: &Sandbox,
) -> Result<PathBuf, SdkError> {
    let tag = builder_tag(&cfg.builder)?;
    let src = src_dir
        .canonicalize()
        .map_err(|e| err(format!("{}: {e}", src_dir.display())))?;
    let manifest = src.join(&cfg.manifest_path);
    if !manifest.is_file() {
        return Err(err(format!("no manifest at {}", manifest.display())));
    }
    if out_dir.is_dir()
        && std::fs::read_dir(out_dir)
            .map_err(|e| err(e.to_string()))?
            .next()
            .is_some()
    {
        return Err(err(format!("{} is not empty", out_dir.display())));
    }
    if cfg.locked {
        check_lock(&manifest)?;
    }
    if let Some(tar) = &sb.builder_tar {
        let tar = tar
            .to_str()
            .ok_or_else(|| err("builder tar path is not UTF-8"))?;
        if !docker_ok(&["load", "-i", tar]) {
            return Err(err(format!("docker load -i {tar} failed")));
        }
    }
    if !docker_ok(&[
        "image",
        "inspect",
        &format!("risczero/risc0-guest-builder:{tag}"),
    ]) {
        if !sb.allow_image_pull {
            return Err(err(format!(
                "builder image risczero/risc0-guest-builder:{tag} is not local and image pull is off (--allow-image-pull, or --builder-local <tar>)"
            )));
        }
        announce("docker.io", "the builder image", "--builder-local");
    }
    // A vendored tree builds with the network off no matter what the caller allows.
    let net = sb.allow_crates_io && !src.join("vendor").is_dir();
    let mut flags = vec![
        "--memory".to_string(),
        sb.memory.clone(),
        "--cpu-period=100000".into(),
        format!("--cpu-quota={}", u64::from(sb.cpus) * 100_000),
    ];
    if net {
        announce("crates.io", "Rust dependencies", "--offline");
    } else {
        flags.extend(["--network".into(), "none".into()]);
    }
    let bin_dir = tempfile::tempdir().map_err(|e| err(e.to_string()))?;
    shim(bin_dir.path(), &find_docker()?, &flags)?;
    let path = std::env::join_paths(std::iter::once(bin_dir.path().to_path_buf()).chain(
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
    ))
    .map_err(|e| err(e.to_string()))?;
    std::fs::create_dir_all(out_dir).map_err(|e| err(e.to_string()))?;
    let out = out_dir.canonicalize().map_err(|e| err(e.to_string()))?;
    let target = out.join(".target"); // fresh every call: a stale target gives a stale image id
    let mut c = Command::new("cargo");
    c.current_dir(&src)
        .args(["risczero", "build", "--manifest-path"])
        .arg(&manifest);
    if !cfg.features.is_empty() {
        c.args(["--features", &cfg.features]);
    }
    c.env("CARGO_TARGET_DIR", &target)
        .env("RISC0_DOCKER_CONTAINER_TAG", tag)
        .env("PATH", path);
    match &sb.log {
        Some(log) => {
            let f =
                std::fs::File::create(log).map_err(|e| err(format!("{}: {e}", log.display())))?;
            c.stdout(f.try_clone().map_err(|e| err(e.to_string()))?)
                .stderr(f);
        }
        None => {
            c.stdout(std::io::stderr()); // build chatter must not mix into the caller's stdout (`build --json`)
        }
    }
    let st = c.status().map_err(|e| {
        err(format!(
            "cargo risczero: {e} (cargo-risczero and Docker are needed)"
        ))
    })?;
    if !st.success() {
        return Err(err(format!("cargo risczero build failed ({st})")));
    }
    let built = target
        .join("riscv32im-risc0-zkvm-elf/docker")
        .join(format!("{}.bin", cfg.bin));
    let elf = out.join(format!("{}.bin", cfg.bin));
    std::fs::copy(&built, &elf).map_err(|e| err(format!("missing {}: {e}", built.display())))?;
    std::fs::remove_dir_all(&target).ok();
    Ok(elf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tag_forms() {
        assert_eq!(
            builder_tag("risczero/risc0-guest-builder:r0.1.91.1").unwrap(),
            "r0.1.91.1"
        );
        assert_eq!(builder_tag("r0.1.91.1").unwrap(), "r0.1.91.1");
        assert!(builder_tag("x@sha256:ab").is_err() && builder_tag("").is_err());
    }

    #[test]
    fn locked_needs_current_lock_and_out_must_be_empty() {
        let d = tempfile::tempdir().unwrap();
        let m = d.path().join("g/Cargo.toml");
        std::fs::create_dir_all(m.parent().unwrap().join("src")).unwrap();
        std::fs::write(
            &m,
            "[package]\nname = \"g\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n",
        )
        .unwrap();
        std::fs::write(m.parent().unwrap().join("src/main.rs"), "fn main() {}").unwrap();
        let cfg = BuildConfig {
            builder: "r0.1.91.1".into(),
            manifest_path: "g/Cargo.toml".into(),
            bin: "g".into(),
            features: String::new(),
            locked: true,
        };
        // The out-dir check runs before anything is written or built.
        assert!(
            rebuild(d.path(), &cfg, d.path())
                .unwrap_err()
                .to_string()
                .contains("not empty")
        );
        // No lockfile: refused, and none is created behind the caller's back.
        let e = rebuild(d.path(), &cfg, &d.path().join("out"))
            .unwrap_err()
            .to_string();
        assert!(e.contains("Cargo.lock is missing or out of date"), "{e}");
        assert!(!m.with_file_name("Cargo.lock").exists() && !d.path().join("out").exists());
    }

    /// A guest whose build.rs tries to reach the network. Needs Docker and the builder image.
    /// Sandbox on: the build fails. Same tree with the network allowed (no vendor/): it builds, so the
    /// failure is the sandbox and nothing else.
    #[test]
    #[ignore = "needs Docker and the builder image"]
    fn sandbox_denies_build_script_network() {
        let d = tempfile::tempdir().unwrap();
        let g = d.path().join("g");
        std::fs::create_dir_all(g.join("src")).unwrap();
        std::fs::write(
            g.join("Cargo.toml"),
            "[package]\nname = \"g\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n",
        )
        .unwrap();
        std::fs::write(g.join("Cargo.lock"), "# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n\n[[package]]\nname = \"g\"\nversion = \"0.1.0\"\n").unwrap();
        // no risc0-zkvm entry point here (that would need crates.io): a bare _start links
        std::fs::write(
            g.join("src/main.rs"),
            "#![no_main]\n#[no_mangle]\npub extern \"C\" fn _start() -> ! { loop {} }\n",
        )
        .unwrap();
        // curl when the image has it, else a TCP connect: either way a denied network fails the script.
        std::fs::write(
            g.join("build.rs"),
            r#"use std::{net::{SocketAddr, TcpStream}, process::Command, time::Duration};
fn main() {
    match Command::new("curl").args(["-sS", "--max-time", "10", "https://example.com"]).status() {
        Ok(s) => assert!(s.success(), "curl could not reach the network"),
        Err(_) => { TcpStream::connect_timeout(&SocketAddr::from(([1, 1, 1, 1], 443)), Duration::from_secs(10)).expect("no network"); }
    }
}
"#,
        )
        .unwrap();
        let cfg = BuildConfig {
            builder: "r0.1.91.1".into(),
            manifest_path: "g/Cargo.toml".into(),
            bin: "g".into(),
            features: String::new(),
            locked: true,
        };
        let e = rebuild(d.path(), &cfg, &d.path().join("denied"))
            .unwrap_err()
            .to_string();
        assert!(e.contains("cargo risczero build failed"), "{e}");
        let open = Sandbox {
            allow_crates_io: true,
            ..Sandbox::default()
        };
        rebuild_with(d.path(), &cfg, &d.path().join("open"), &open)
            .expect("control build with network failed");
    }
}
