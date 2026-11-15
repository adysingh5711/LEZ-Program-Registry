//! `verify` step 1: get the source tree an entry points at. The archive on Logos Storage comes
//! first and is checked against the on-chain SHA-256. Git is used only when the user allowed it, and
//! the checked-out commit must equal the entry's. Nothing else is trusted: the URL and commit are
//! untrusted chain data, so neither can look like a git option.

use super::VerifyError;
use crate::config::Config;
use crate::disclosure::{announce, host_of};
use crate::marks::Reason;
use crate::storage::{BlobError, Blobs};
use registry_core::Entry;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::process::Command;
use std::time::Duration;
use tar::Archive;

/// Cap on a source archive (it holds vendored dependencies).
const MAX_ARCHIVE: usize = 256 << 20;
const TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceOrigin {
    Storage,
    Git,
}

/// Put the entry's source tree in `dest` (created if missing, must be empty).
// ponytail: an archive that fails does not fall back to git; the entry names one source and a
// mismatch there is a result, not a reason to try another. Add a fallback only for "node down".
pub fn fetch_source(
    cfg: &Config,
    blobs: &dyn Blobs,
    entry: &Entry,
    dest: &Path,
) -> Result<SourceOrigin, VerifyError> {
    std::fs::create_dir_all(dest)
        .map_err(|e| VerifyError::new(Reason::LocalError, format!("{}: {e}", dest.display())))?;
    if let (Some(cid), Some(want)) = (&entry.source_cid, &entry.source_sha256) {
        let bytes = blobs.get(cid, MAX_ARCHIVE, TIMEOUT).map_err(|e| match e {
            BlobError::NotConfigured => VerifyError::new(
                Reason::NoStorageNode,
                "no storage node configured for the archive",
            ),
            BlobError::Unresolvable(r) => VerifyError::new(
                Reason::ArchiveNotFound,
                format!("archive not available: {r}"),
            ),
        })?;
        if Sha256::digest(&bytes)[..] != want[..] {
            return Err(VerifyError::new(
                Reason::ArchiveHashDiffers,
                "archive does not match the entry's SHA-256",
            ));
        }
        // `unpack` refuses entries that would land outside `dest`.
        Archive::new(bytes.as_slice())
            .unpack(dest)
            .map_err(|e| VerifyError::new(Reason::ArchiveInvalid, format!("bad archive: {e}")))?;
        return Ok(SourceOrigin::Storage);
    }
    if cfg.allow_git && !entry.source_url.is_empty() {
        git_checkout(&entry.source_url, &entry.source_commit, dest)?;
        return Ok(SourceOrigin::Git);
    }
    Err(if entry.source_url.is_empty() {
        VerifyError::new(Reason::NoSource, "no archive and no source_url")
    } else {
        VerifyError::new(Reason::GitOff, "no archive and git disabled")
    })
}

fn git_checkout(url: &str, commit: &str, dest: &Path) -> Result<(), VerifyError> {
    if url.starts_with('-') || commit.is_empty() || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(VerifyError::new(
            Reason::NoSource,
            "source_url or source_commit is not usable",
        ));
    }
    let git = |args: &[&str]| -> Result<String, VerifyError> {
        let o = Command::new("git")
            .current_dir(dest)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_ALLOW_PROTOCOL", "https:http:file") // no ext:: and no other helpers
            .args(args)
            .output()
            .map_err(|e| VerifyError::new(Reason::GitFailed, format!("git: {e}")))?;
        if o.status.success() {
            return Ok(String::from_utf8_lossy(&o.stdout).trim().to_string());
        }
        Err(VerifyError::new(
            Reason::GitFailed,
            format!(
                "git {} failed: {}",
                args[0],
                String::from_utf8_lossy(&o.stderr).trim()
            ),
        ))
    };
    git(&["init", "-q"])?;
    let host = host_of(url);
    if !host.is_empty() {
        announce(host, "the source repository", "--no-git");
    }
    git(&["fetch", "-q", "--depth", "1", "--", url, commit])?;
    git(&["checkout", "-q", "--detach", "FETCH_HEAD"])?;
    let head = git(&["rev-parse", "HEAD"])?;
    // The entry may hold an abbreviated commit; the full hash must start with it.
    if !head.to_lowercase().starts_with(&commit.to_lowercase()) {
        return Err(VerifyError::new(
            Reason::CommitDiffers,
            format!("checked out {head}, entry says {commit}"),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::MemBlobs;
    use registry_core::{AccountId, BuildConfig, Kind, LAYOUT};

    fn entry() -> Entry {
        Entry {
            layout: LAYOUT,
            kind: Kind::Deployer,
            program: AccountId([5; 32]),
            image_id: [2; 32],
            author: AccountId([6; 32]),
            name: "n".into(),
            version: "1".into(),
            author_label: "a".into(),
            description: "d".into(),
            tags: vec![],
            idl_cid: String::new(),
            idl_sha256: [0; 32],
            listing_cid: String::new(),
            listing_sha256: [0; 32],
            source_url: String::new(),
            source_commit: String::new(),
            source_cid: None,
            source_sha256: None,
            build: BuildConfig {
                builder: String::new(),
                manifest_path: String::new(),
                bin: String::new(),
                features: String::new(),
                locked: true,
            },
            registered_at_ms: 1,
            updated_at_ms: 1,
            revision: 0,
            seq: 0,
            prev_global: None,
            prev_by_author: None,
            prev_third_party: None,
        }
    }

    fn tar_of(name: &str, data: &[u8]) -> Vec<u8> {
        let mut b = tar::Builder::new(vec![]);
        let mut h = tar::Header::new_gnu();
        h.set_size(data.len() as u64);
        h.set_mode(0o644);
        b.append_data(&mut h, name, data).unwrap();
        b.into_inner().unwrap()
    }

    fn with_archive(m: &MemBlobs, bytes: &[u8]) -> Entry {
        let mut e = entry();
        e.source_cid = Some(m.put(bytes).unwrap());
        e.source_sha256 = Some(Sha256::digest(bytes).into());
        e
    }

    #[test]
    fn verify_source_good_archive() {
        let (m, d) = (MemBlobs::default(), tempfile::tempdir().unwrap());
        let e = with_archive(&m, &tar_of("g/Cargo.toml", b"x"));
        assert_eq!(
            fetch_source(&Config::default(), &m, &e, d.path()).unwrap(),
            SourceOrigin::Storage
        );
        assert_eq!(std::fs::read(d.path().join("g/Cargo.toml")).unwrap(), b"x");
    }

    #[test]
    fn verify_source_wrong_hash() {
        let (m, d) = (MemBlobs::default(), tempfile::tempdir().unwrap());
        let mut e = with_archive(&m, &tar_of("a", b"x"));
        e.source_sha256 = Some([9; 32]);
        let r = fetch_source(&Config::default(), &m, &e, d.path());
        assert_eq!(r.unwrap_err().reason, Reason::ArchiveHashDiffers);
        assert_eq!(
            std::fs::read_dir(d.path()).unwrap().count(),
            0,
            "nothing unpacked"
        );
    }

    #[test]
    fn verify_source_git_disabled_or_missing() {
        let (m, d) = (MemBlobs::default(), tempfile::tempdir().unwrap());
        let mut e = entry();
        e.source_url = "https://example.invalid/r.git".into();
        e.source_commit = "abc123".into();
        let r = fetch_source(&Config::default(), &m, &e, d.path());
        let err = r.unwrap_err();
        assert_eq!(err.reason, Reason::GitOff);
        assert!(err.to_string().starts_with("source unavailable: "));
        // no archive and no URL: nothing to fetch at all
        let r = fetch_source(&Config::default(), &m, &entry(), d.path());
        assert_eq!(r.unwrap_err().reason, Reason::NoSource);
        // an archive CID the node does not hold is unavailable, not a mismatch
        let mut e2 = entry();
        e2.source_cid = Some("nope".into());
        e2.source_sha256 = Some([1; 32]);
        assert_eq!(
            fetch_source(&Config::default(), &m, &e2, d.path())
                .unwrap_err()
                .reason,
            Reason::ArchiveNotFound
        );
    }

    #[test]
    fn verify_source_git_checks_commit_and_option_injection() {
        let (m, d, repo) = (
            MemBlobs::default(),
            tempfile::tempdir().unwrap(),
            tempfile::tempdir().unwrap(),
        );
        let sh = |dir: &Path, a: &[&str]| {
            let o = Command::new("git")
                .current_dir(dir)
                .args(a)
                .output()
                .unwrap();
            assert!(o.status.success(), "git {a:?}");
            String::from_utf8_lossy(&o.stdout).trim().to_string()
        };
        sh(repo.path(), &["init", "-q"]);
        std::fs::write(repo.path().join("f"), "hi").unwrap();
        sh(repo.path(), &["add", "f"]);
        sh(
            repo.path(),
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-qm",
                "c",
            ],
        );
        let head = sh(repo.path(), &["rev-parse", "HEAD"]);
        let cfg = Config {
            allow_git: true,
            ..Config::default()
        };
        let mut e = entry();
        e.source_url = repo.path().to_string_lossy().into_owned();
        e.source_commit = head;
        assert_eq!(
            fetch_source(&cfg, &m, &e, d.path()).unwrap(),
            SourceOrigin::Git
        );
        assert_eq!(std::fs::read(d.path().join("f")).unwrap(), b"hi");
        // an option-shaped URL or commit is refused before git runs
        let (d2, mut bad) = (tempfile::tempdir().unwrap(), e.clone());
        bad.source_url = "--upload-pack=touch x".into();
        assert_eq!(
            fetch_source(&cfg, &m, &bad, d2.path()).unwrap_err().reason,
            Reason::NoSource
        );
        bad.source_url = e.source_url.clone();
        bad.source_commit = "--all".into();
        assert_eq!(
            fetch_source(&cfg, &m, &bad, d2.path()).unwrap_err().reason,
            Reason::NoSource
        );
        // a commit the repository does not have (commit-differs needs a server that lies about HEAD)
        let (d3, mut other) = (tempfile::tempdir().unwrap(), e.clone());
        other.source_commit = "0".repeat(40);
        assert_eq!(
            fetch_source(&cfg, &m, &other, d3.path())
                .unwrap_err()
                .reason,
            Reason::GitFailed
        );
    }
}
