//! `verify`: rebuild a registered program from its source and compare with the live program.

use super::{id_arg, kind_name, load_config};
use crate::{NetFlags, Network};
use clap::Args;
use registry_sdk::{
    CtlBlobs, MATCH_MEANS, Mark, Opts, Reason, Report, RpcChain, Sandbox, SourceOrigin, Verdict,
    local_result, verify,
};
use serde_json::json;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Args)]
pub struct Cmd {
    /// Program account (base58)
    program: String,
    /// Verify the third-party entry by this author instead of the deployer entry
    #[arg(long, value_name = "AUTHOR")]
    third_party: Option<String>,
    /// Also compare the rebuilt ELF byte for byte with the one the loader holds
    #[arg(long)]
    elf: bool,
}

fn hex32(b: &[u8; 32]) -> String {
    hex::encode(b)
}

fn origin(o: Option<SourceOrigin>) -> &'static str {
    match o {
        Some(SourceOrigin::Storage) => "Logos Storage archive",
        Some(SourceOrigin::Git) => "git",
        None => "none",
    }
}

fn paths(v: &[PathBuf]) -> Vec<String> {
    v.iter().map(|p| p.display().to_string()).collect()
}

/// The command that repeats this run.
fn rerun(c: &Cmd, network: Network, flags: &NetFlags) -> String {
    let net = match network {
        Network::Local => "local",
        Network::Testnet => "testnet",
    };
    let mut s = format!("lez-registry --network {net} verify {}", c.program);
    if let Some(a) = &c.third_party {
        s.push_str(&format!(" --third-party {a}"));
    }
    if c.elf {
        s.push_str(" --elf");
    }
    s.push_str(&flags.repeat());
    s
}

/// Only a match is a "local mark"; any other recorded verdict is a plain result. A record from an
/// old reader has an empty `claim` for non-matches, so nothing here slices it unchecked. `kept` is
/// the record on file when this run did not replace it (an inconclusive run, or a plain match
/// after `elf-differs`).
fn mark_line(verdict: &Verdict, mark: Option<&Mark>, kept: Option<&Mark>) -> String {
    match (verdict, mark, kept) {
        (Verdict::Match, Some(m), _) => format!(
            "local mark    written (claim {})",
            m.claim.get(..16).unwrap_or(&m.claim)
        ),
        (_, Some(m), _) => format!("local result  recorded ({})", m.verdict.name()),
        (_, None, Some(k)) => format!(
            "local result  kept (an earlier {} for this claim is on file)",
            k.verdict.name()
        ),
        (_, None, None) => "local result  not recorded".into(),
    }
}

fn print(r: &Report, kept: Option<&Mark>, c: &Cmd, network: Network, net: &NetFlags) {
    let e = &r.entry;
    println!("{}", r.verdict.word());
    match &r.verdict {
        Verdict::BuildFailed(log) => println!("build log     {}", log.display()),
        Verdict::SourceUnavailable(why) => println!("reason        {why}"),
        Verdict::Stale => println!(
            "reason        the loader header points at another image than the entry; update the entry (update --refresh-image)"
        ),
        _ => {}
    }
    println!("program       {} ({} entry)", c.program, kind_name(e.kind));
    println!("builder       {}", e.build.builder);
    println!("commit        {}", e.source_commit);
    println!("source        {}", origin(r.origin));
    println!(
        "rebuilt id    {}",
        r.rebuilt_image_id
            .as_ref()
            .map_or("not built".into(), hex32)
    );
    println!("live id       {}", hex32(&r.live_image_id));
    println!("entry id      {}", hex32(&e.image_id));
    if let Some(eq) = r.elf_equal {
        println!(
            "deployed ELF  {}",
            if eq {
                "identical to the rebuild"
            } else {
                "differs from the rebuild"
            }
        );
    }
    let list = |v: &[PathBuf]| {
        if v.is_empty() {
            "none".to_string()
        } else {
            paths(v).join(", ")
        }
    };
    println!("build scripts {}", list(&r.scan.build_scripts));
    println!("proc macros   {}", list(&r.scan.proc_macros));
    println!("{}", mark_line(&r.verdict, r.mark.as_ref(), kept));
    println!("re-run        {}", rerun(c, network, net));
    println!("\n{MATCH_MEANS}");
}

pub fn run(c: Cmd, network: Network, as_json: bool, net: &NetFlags) -> Result<ExitCode, String> {
    let cfg = net.apply(load_config(network)?);
    let program = id_arg(&c.program)?;
    let author = c.third_party.as_deref().map(id_arg).transpose()?;
    let chain = RpcChain::new(&cfg.sequencer_url).map_err(|e| e.to_string())?;
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64);
    let opts = Opts {
        third_party_author: author,
        elf: c.elf,
        sandbox: Sandbox {
            allow_crates_io: cfg.allow_crates_io,
            allow_image_pull: cfg.allow_image_pull,
            builder_tar: net.builder_local.clone(),
            ..Sandbox::default()
        },
        log: std::env::temp_dir().join(format!("lez-registry-verify-{}.log", c.program)),
        now_ms,
        marks_path: None,
    };
    let r =
        verify(&cfg, &chain, &CtlBlobs::new(&cfg), program, &opts).map_err(|e| e.to_string())?;
    if as_json {
        let (log, reason) = match &r.verdict {
            Verdict::BuildFailed(p) => (Some(p.display().to_string()), None),
            Verdict::SourceUnavailable(w) => (None, Some(w.clone())),
            _ => (None, None),
        };
        println!(
            "{}",
            json!({
                "program": c.program, "verdict": r.verdict.word(), "reason": reason, "reason_code": r.reason.map(Reason::name), "recorded": r.mark.is_some(), "build_log": log, "kind": kind_name(r.entry.kind),
                "builder": r.entry.build.builder, "commit": r.entry.source_commit, "source": origin(r.origin),
                "rebuilt_image_id": r.rebuilt_image_id.as_ref().map(hex32), "live_image_id": hex32(&r.live_image_id),
                "entry_image_id": hex32(&r.entry.image_id), "elf_equal": r.elf_equal,
                "build_scripts": paths(&r.scan.build_scripts), "proc_macros": paths(&r.scan.proc_macros),
                "mark_written": r.verdict == Verdict::Match && r.mark.is_some(), "rerun": rerun(&c, network, net), "note": MATCH_MEANS,
            })
        );
    } else {
        // A run that wrote nothing may have left an earlier result on file; name it.
        let kept = match (&r.mark, &r.verdict) {
            (None, Verdict::Stale) => None,
            (None, _) => {
                local_result(&cfg, &r.entry, r.live_image_id).map_err(|e| e.to_string())?
            }
            _ => None,
        };
        print(&r, kept.as_ref(), &c, network, net);
    }
    Ok(if r.verdict == Verdict::Match {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(verdict: &str, claim: &str) -> Mark {
        serde_json::from_value(json!({
            "image_id": "", "commit": "", "builder": "", "at_ms": 0, "claim": claim, "verdict": verdict,
        }))
        .unwrap()
    }

    #[test]
    fn mark_lines_name_the_recorded_or_kept_result() {
        let m = mark("mismatch", "");
        // a non-match record has an empty claim and cannot panic the line
        assert_eq!(
            mark_line(&Verdict::Mismatch, Some(&m), None),
            "local result  recorded (mismatch)"
        );
        assert_eq!(
            mark_line(&Verdict::Stale, None, None),
            "local result  not recorded"
        );
        assert_eq!(
            mark_line(&Verdict::Mismatch, None, Some(&m)),
            "local result  kept (an earlier mismatch for this claim is on file)"
        );
        // a plain match that left an `elf-differs` mismatch on file is kept too
        assert!(mark_line(&Verdict::Match, None, Some(&m)).contains("kept (an earlier mismatch"));
        // a match with a short or empty claim still cannot panic
        assert!(mark_line(&Verdict::Match, Some(&mark("match", "")), None).contains("written"));
        let full = "ab".repeat(32);
        let l = mark_line(&Verdict::Match, Some(&mark("match", &full)), None);
        assert_eq!(l, format!("local mark    written (claim {})", &full[..16]));
    }
}
