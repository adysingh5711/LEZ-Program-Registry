//! `doctor`: what is missing before it fails silently (ADR-22). One `Check` per dependency, in run order.
//! Nothing here opens a key file: the wallet check only looks at the folder.

use crate::chain::Chain;
use crate::config::Config;
use crate::loader::read_header;
use crate::storage::{BlobError, CtlBlobs};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

/// Image id of the registry guest this SDK was built with: 32 bytes as 64 hex digits.
const BUILT_IN_IMAGE_ID: &str = include_str!("../../artifacts/image_id.txt");
/// Builder image tag: `BUILDER_TAG` from pins.conf, read when this crate is built.
pub fn builder_tag() -> &'static str {
    include_str!("../../pins.conf")
        .lines()
        .find_map(|l| l.strip_prefix("BUILDER_TAG="))
        .unwrap_or("")
        .trim()
}
/// Clock skew limits in ms. Registrations carry a 600 s validity window (spike T5).
const WARN_SKEW_MS: u64 = 60_000;
const FAIL_SKEW_MS: u64 = 300_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pass,
    Warn,
    Fail,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub name: &'static str,
    pub status: Status,
    pub detail: String,
    pub hint: String,
}

fn check(name: &'static str, status: Status, detail: impl Into<String>, hint: &str) -> Check {
    let hint = if status == Status::Pass {
        String::new()
    } else {
        hint.into()
    };
    Check {
        name,
        status,
        detail: detail.into(),
        hint,
    }
}

/// All six checks against the real machine.
pub fn checks(chain: &impl Chain, cfg: &Config) -> Vec<Check> {
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64);
    let mut v = chain_checks(chain, cfg, now_ms);
    v.push(storage_check(cfg));
    v.push(wallet_check(
        std::env::var_os(wallet::HOME_DIR_ENV_VAR)
            .map(PathBuf::from)
            .as_deref(),
    ));
    v.push(docker_check(builder_tag()));
    v
}

/// Sequencer, clock and registry: the checks that need only a `Chain` and a clock reading.
pub fn chain_checks(chain: &impl Chain, cfg: &Config, now_ms: u64) -> Vec<Check> {
    let mut v = vec![];
    let up = chain.latest_block_time_ms();
    // One call answers for both the sequencer and the clock.
    match &up {
        Err(e) => v.push(check("sequencer", Status::Fail, format!("{}: {e}", cfg.sequencer_url), "Start it: scripts/lez-local.sh start, or set sequencer_url with `lez-registry config set`.")),
        Ok(_) => v.push(check("sequencer", Status::Pass, format!("answers at {}", cfg.sequencer_url), "")),
    }
    v.push(match up {
        Err(_) => check(
            "clock",
            Status::Warn,
            "cannot read block time",
            "Fix the sequencer first.",
        ),
        Ok(None) => check(
            "clock",
            Status::Warn,
            "cannot read block time",
            "The node returned no block.",
        ),
        Ok(Some(t)) => clock(now_ms, t),
    });
    v.push(registry_check(chain, cfg));
    v
}

fn clock(now_ms: u64, block_ms: u64) -> Check {
    let skew = now_ms.abs_diff(block_ms);
    let (secs, dir) = (
        skew / 1000,
        if now_ms >= block_ms {
            "ahead of"
        } else {
            "behind"
        },
    );
    let st = if skew > FAIL_SKEW_MS {
        Status::Fail
    } else if skew > WARN_SKEW_MS {
        Status::Warn
    } else {
        Status::Pass
    };
    let hint = "Set the system clock automatically. A registration is valid for 600 s and a wrong clock fails silently.";
    check(
        "clock",
        st,
        format!("local time is {secs} s {dir} the newest block"),
        hint,
    )
}

fn registry_check(chain: &impl Chain, cfg: &Config) -> Check {
    let hint = "Deploy it (scripts/deploy.sh) and set registry_id with `lez-registry config set registry_id <id>`.";
    match read_header(chain, cfg.registry_id) {
        Err(e) => check("registry", Status::Fail, format!("cannot read: {e}"), hint),
        Ok(None) => check(
            "registry",
            Status::Fail,
            format!(
                "no program at {}",
                bs58::encode(cfg.registry_id).into_string()
            ),
            hint,
        ),
        Ok(Some(h)) => {
            let frozen = if h.immutable {
                "frozen (immutable true)"
            } else {
                "mutable (immutable false)"
            };
            if hex::encode(h.image_id) == BUILT_IN_IMAGE_ID.trim() {
                check(
                    "registry",
                    Status::Pass,
                    format!("image id matches this SDK build, {frozen}"),
                    "",
                )
            } else {
                check(
                    "registry",
                    Status::Warn,
                    format!("registry code differs from this SDK build, {frozen}"),
                    "Check the registry id, or update this client. Compare with `show` on a known entry.",
                )
            }
        }
    }
}

/// logosctl found, daemon up, node running. Warn only: reads work without a node.
fn storage_check(cfg: &Config) -> Check {
    let hint = "Reads work without it. For writes with an IDL: scripts/storage-local.sh start, or set storage_ctl / LOGOSCTL.";
    match CtlBlobs::new(cfg).node_running() {
        Ok(true) => check("storage", Status::Pass, "logosctl found, node running", ""),
        Ok(false) => check("storage", Status::Warn, "daemon up, node not running", hint),
        Err(BlobError::NotConfigured) => check("storage", Status::Warn, "logosctl not found", hint),
        Err(e) => check("storage", Status::Warn, e.to_string(), hint),
    }
}

/// `home` is the value of `LEE_WALLET_HOME_DIR`. Writes need it set; reads do not. Never opens a file in it.
fn wallet_check(home: Option<&Path>) -> Check {
    let hint = "Writes need a wallet. Set LEE_WALLET_HOME_DIR to your wallet folder (reads work without one).";
    match home {
        None => check(
            "wallet",
            Status::Warn,
            "LEE_WALLET_HOME_DIR is not set",
            hint,
        ),
        Some(p) if p.is_dir() => check(
            "wallet",
            Status::Pass,
            format!("wallet folder {}", p.display()),
            "",
        ),
        Some(p) => check(
            "wallet",
            Status::Warn,
            format!("no folder at {}", p.display()),
            hint,
        ),
    }
}

/// `docker info` succeeds and the builder image is present. Warn only: `build` and `verify` need it.
fn docker_check(tag: &str) -> Check {
    let hint = "Needed for `build` and `verify` only. Start Docker, then run scripts/build-guest.sh once to fetch the builder image.";
    let run = |args: &[&str]| {
        Command::new("docker")
            .args(args)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
    };
    match run(&["info"]) {
        Err(_) => return check("docker", Status::Warn, "docker not found", hint),
        Ok(o) if !o.status.success() => {
            return check("docker", Status::Warn, "docker is not running", hint);
        }
        Ok(_) => {}
    }
    // The builder image is `risczero/risc0-guest-builder:<tag>`.
    let img = format!("risczero/risc0-guest-builder:{tag}");
    match run(&["image", "inspect", &img]) {
        Ok(o) if o.status.success() => check(
            "docker",
            Status::Pass,
            format!("running, {img} present"),
            "",
        ),
        _ => check(
            "docker",
            Status::Warn,
            format!("running, {img} not pulled"),
            hint,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::MemChain;
    use crate::loader::{Header, LOADER_ID, encode_header};

    fn built_in() -> [u8; 32] {
        hex::decode(BUILT_IN_IMAGE_ID.trim())
            .unwrap()
            .try_into()
            .unwrap()
    }

    fn by(v: &[Check], n: &str) -> Check {
        v.iter().find(|c| c.name == n).unwrap().clone()
    }

    #[test]
    fn builder_tag_comes_from_pins() {
        assert!(builder_tag().starts_with("r0."));
    }

    #[test]
    fn clock_levels() {
        let now = 10_000_000;
        assert_eq!(clock(now, now - 59_000).status, Status::Pass);
        assert_eq!(clock(now, now - 61_000).status, Status::Warn);
        assert_eq!(
            clock(now, now + 61_000).status,
            Status::Warn,
            "behind counts too"
        );
        assert_eq!(clock(now, now - 301_000).status, Status::Fail);
        assert!(clock(now, now - 1000).hint.is_empty());
    }

    #[test]
    fn no_block_time_is_a_warning_and_a_missing_registry_fails() {
        let c = MemChain::default();
        let cfg = Config {
            registry_id: [5; 32],
            ..Config::default()
        };
        let v = chain_checks(&c, &cfg, 1_000_000);
        assert_eq!(by(&v, "sequencer").status, Status::Pass);
        assert_eq!(by(&v, "clock").status, Status::Warn);
        assert_eq!(by(&v, "clock").detail, "cannot read block time");
        assert_eq!(by(&v, "registry").status, Status::Fail);
    }

    #[test]
    fn image_id_mismatch_warns_and_match_passes() {
        let c = MemChain::default();
        let cfg = Config {
            registry_id: [5; 32],
            ..Config::default()
        };
        let mut h = Header {
            image_id: [1; 32],
            first_segment: [2; 32],
            immutable: true,
        };
        c.set_state([5; 32], LOADER_ID, encode_header(&h));
        let r = by(&chain_checks(&c, &cfg, 0), "registry");
        assert_eq!(r.status, Status::Warn);
        assert!(
            r.detail
                .starts_with("registry code differs from this SDK build")
        );
        assert!(r.detail.contains("immutable true"));
        h.image_id = built_in();
        h.immutable = false;
        c.set_state([5; 32], LOADER_ID, encode_header(&h));
        let r = by(&chain_checks(&c, &cfg, 0), "registry");
        assert_eq!(r.status, Status::Pass);
        assert!(r.detail.contains("immutable false"));
    }

    #[test]
    fn clock_skew_from_the_chain_is_reported() {
        let c = MemChain::default();
        c.set_block_time_ms(Some(1_000_000));
        let v = chain_checks(&c, &Config::default(), 1_000_000 + 400_000);
        assert_eq!(by(&v, "clock").status, Status::Fail);
    }

    #[test]
    fn wallet_folder() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(wallet_check(Some(d.path())).status, Status::Pass);
        assert_eq!(
            wallet_check(Some(&d.path().join("nope"))).status,
            Status::Warn
        );
        assert_eq!(wallet_check(None).status, Status::Warn);
    }
}
