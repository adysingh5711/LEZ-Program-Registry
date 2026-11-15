//! Reproducible builds and, later, verification of registered programs.

pub mod archive;
pub mod rebuild;
pub use archive::archive;
pub use rebuild::{Sandbox, rebuild, rebuild_with};
pub mod image;
pub use image::{image_id, user_elf};
pub mod scan;
pub use scan::{Scan, scan};
pub mod source;
pub use source::{SourceOrigin, fetch_source};

use crate::chain::Chain;
use crate::config::{Config, Id};
use crate::error::SdkError;
use crate::loader::{read_deployed_elf, read_header};
use crate::marks::{Mark, Outcome, Reason, TrustState, set_result, set_result_at};
use crate::storage::Blobs;
use crate::write::find_entry;
use registry_core::{BuildConfig, Entry, Kind};
use std::path::{Path, PathBuf};

/// The sentence every report ends with. Match is a statement about provenance, not safety.
pub const MATCH_MEANS: &str = "Match means the bytecode at P was built from this source with this builder. It does not mean the source is safe.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// The rebuilt image id equals the live header's and the entry's.
    Match,
    /// The rebuild differs from the live program (or its deployed bytes).
    Mismatch,
    /// The loader header was repointed after the entry was written: there is nothing to rebuild against.
    Stale,
    /// The container build failed; the log holds its output.
    BuildFailed(PathBuf),
    SourceUnavailable(String),
}

impl Verdict {
    pub fn word(&self) -> &'static str {
        match self {
            Self::Match => "Match",
            Self::Mismatch => "Mismatch",
            Self::Stale => "Stale",
            Self::BuildFailed(_) => "BuildFailed",
            Self::SourceUnavailable(_) => "SourceUnavailable",
        }
    }
}

pub struct Opts {
    /// Verify the third-party entry by this author instead of the deployer entry.
    pub third_party_author: Option<Id>,
    /// Also compare the rebuilt ELF byte for byte with the one the loader holds.
    pub elf: bool,
    pub sandbox: Sandbox,
    /// Where the build output goes (also named by `BuildFailed`).
    pub log: PathBuf,
    pub now_ms: u64,
    /// `verified.json` to write the result to; `None` is the user's default path.
    pub marks_path: Option<PathBuf>,
}

/// Everything an evaluator needs to repeat and judge one verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub program: Id,
    pub entry: Entry,
    pub verdict: Verdict,
    pub origin: Option<SourceOrigin>,
    pub live_image_id: [u8; 32],
    pub rebuilt_image_id: Option<[u8; 32]>,
    /// `None` when `--elf` was not asked or nothing was rebuilt.
    pub elf_equal: Option<bool>,
    pub scan: Scan,
    /// Why, for a `Mismatch` and for `SourceUnavailable`; `None` otherwise.
    pub reason: Option<Reason>,
    /// The record this run wrote, for any verdict but `Stale`. `None` for `Stale` and when the
    /// record already on file was kept (an inconclusive run never replaces a match or mismatch).
    pub mark: Option<Mark>,
}

fn rebuild_error(e: SdkError, log: &Path) -> Verdict {
    // The log holds the container's output when it ran; the error closes it (and is all there is when
    // the build never started: no docker, stale lockfile).
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
    {
        writeln!(f, "\n{e}").ok();
    }
    Verdict::BuildFailed(log.to_path_buf())
}

/// resolve, fetch source, scan, rebuild, image id, compare. Never returns `Err` for a verdict;
/// `Err` is for what is not a verdict: no entry, no program, the chain unreachable.
pub fn verify(
    cfg: &Config,
    chain: &impl Chain,
    blobs: &dyn Blobs,
    program: Id,
    opts: &Opts,
) -> Result<Report, SdkError> {
    verify_with(cfg, chain, blobs, program, opts, rebuild_with)
}

/// [`verify`] with the build step replaced (unit tests run without Docker).
pub fn verify_with(
    cfg: &Config,
    chain: &impl Chain,
    blobs: &dyn Blobs,
    program: Id,
    opts: &Opts,
    build: impl Fn(&Path, &BuildConfig, &Path, &Sandbox) -> Result<PathBuf, SdkError>,
) -> Result<Report, SdkError> {
    let (kind, author) = opts
        .third_party_author
        .map_or((Kind::Deployer, program), |a| (Kind::ThirdParty, a));
    let entry = find_entry(chain, cfg, kind, program, author)?
        .ok_or_else(|| SdkError::Config("no such entry: register the program first".into()))?;
    let live = read_header(chain, program)?
        .ok_or_else(|| SdkError::Config("the account holds no program (no loader header)".into()))?
        .image_id;
    let mut r = Report {
        program,
        entry,
        verdict: Verdict::Stale,
        origin: None,
        live_image_id: live,
        rebuilt_image_id: None,
        elf_equal: None,
        scan: Scan::default(),
        reason: None,
        mark: None,
    };
    if r.entry.image_id != live {
        return Ok(r);
    }
    if let Some(d) = opts.log.parent() {
        std::fs::create_dir_all(d).map_err(|e| SdkError::Build(format!("{}: {e}", d.display())))?;
    }
    std::fs::remove_file(&opts.log).ok(); // never show an older run's log
    let work = tempfile::tempdir().map_err(|e| SdkError::Build(e.to_string()))?;
    let src = work.path().join("src");
    r.origin = match fetch_source(cfg, blobs, &r.entry, &src) {
        Ok(o) => Some(o),
        Err(e) => {
            r.verdict = Verdict::SourceUnavailable(e.to_string());
            r.reason = Some(e.reason);
            record(cfg, &mut r, opts, false)?;
            return Ok(r);
        }
    };
    r.scan = scan(&src)?;
    let sb = Sandbox {
        log: Some(opts.log.clone()),
        ..opts.sandbox.clone()
    };
    let built = build(&src, &r.entry.build, &work.path().join("out"), &sb).and_then(|elf| {
        std::fs::read(&elf).map_err(|e| SdkError::Build(format!("{}: {e}", elf.display())))
    });
    let bin = match built {
        Ok(b) => b,
        Err(e) => {
            r.verdict = rebuild_error(e, &opts.log);
            record(cfg, &mut r, opts, false)?;
            return Ok(r);
        }
    };
    let elf = user_elf(&bin)?;
    let rebuilt = image_id(elf)?;
    r.rebuilt_image_id = Some(rebuilt);
    if opts.elf {
        r.elf_equal = Some(read_deployed_elf(chain, program)?.is_some_and(|d| d == elf));
    }
    r.verdict = if rebuilt == live && r.elf_equal != Some(false) {
        Verdict::Match
    } else {
        r.reason = Some(if rebuilt == live {
            Reason::ElfDiffers
        } else {
            Reason::ImageIdDiffers
        });
        Verdict::Mismatch
    };
    record(cfg, &mut r, opts, opts.elf)?;
    Ok(r)
}

/// Write the run to `verified.json` (deployer and third-party entries each have their own slot).
fn record(cfg: &Config, r: &mut Report, opts: &Opts, elf: bool) -> Result<(), SdkError> {
    let verdict = match r.verdict {
        Verdict::Match => TrustState::Match,
        Verdict::Mismatch => TrustState::Mismatch,
        Verdict::BuildFailed(_) => TrustState::BuildFailed,
        Verdict::SourceUnavailable(_) => TrustState::SourceUnavailable,
        Verdict::Stale => return Ok(()), // a live chain fact, never stored
    };
    let out = Outcome {
        verdict,
        reason: r.reason,
        rebuilt_image_id: r.rebuilt_image_id,
        elf,
    };
    r.mark = match &opts.marks_path {
        Some(p) => set_result_at(cfg, &r.entry, &out, opts.now_ms, p)?,
        None => set_result(cfg, &r.entry, &out, opts.now_ms)?,
    };
    Ok(())
}

/// Why `verify` could not get the source: a closed `reason` code plus free `detail` for the person
/// running the command (never stored).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyError {
    pub reason: Reason,
    pub detail: String,
}

impl VerifyError {
    pub fn new(reason: Reason, detail: impl Into<String>) -> Self {
        Self {
            reason,
            detail: detail.into(),
        }
    }
}

impl std::fmt::Display for VerifyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // a source that was obtained but is not what the entry says, versus none obtained
        let prefix = match self.reason {
            Reason::ArchiveHashDiffers | Reason::ArchiveInvalid | Reason::CommitDiffers => {
                "source does not match the entry"
            }
            _ => "source unavailable",
        };
        write!(f, "{prefix}: {}", self.detail)
    }
}
impl std::error::Error for VerifyError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::MemChain;
    use crate::loader::{Header, LOADER_ID, encode_header};
    use crate::storage::MemBlobs;
    use registry_core::{AccountId, AccountRecord, LAYOUT, State, encode_record};
    use sha2::{Digest, Sha256};

    const P: Id = [5; 32];
    const REG: Id = [9; 32];

    fn artifacts() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../artifacts")
    }

    fn good_id() -> [u8; 32] {
        let bin = std::fs::read(artifacts().join("registry.bin")).unwrap();
        image_id(user_elf(&bin).unwrap()).unwrap()
    }

    fn cfg() -> Config {
        Config {
            registry_id: REG,
            ..Config::default()
        }
    }

    /// An entry with a one-file archive in `blobs`.
    fn entry(blobs: &MemBlobs, image: [u8; 32]) -> Entry {
        let mut b = tar::Builder::new(vec![]);
        let mut h = tar::Header::new_gnu();
        h.set_size(1);
        h.set_mode(0o644);
        b.append_data(&mut h, "g/Cargo.toml", &b"x"[..]).unwrap();
        let tar = b.into_inner().unwrap();
        Entry {
            layout: LAYOUT,
            kind: Kind::Deployer,
            program: AccountId(P),
            image_id: image,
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
            source_commit: "abc".into(),
            source_cid: Some(blobs.put(&tar).unwrap()),
            source_sha256: Some(Sha256::digest(&tar).into()),
            build: BuildConfig {
                builder: "r0".into(),
                manifest_path: "g/Cargo.toml".into(),
                bin: "g".into(),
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

    fn plant(c: &MemChain, e: Entry, live: [u8; 32]) {
        let a = AccountRecord {
            layout: LAYOUT,
            canonical: Some(e),
            tp_head: None,
            tp_count: 0,
            author_head: None,
            author_count: 0,
        };
        c.set_state(P, REG, encode_record(&State::Account(a)));
        c.set_state(
            P,
            LOADER_ID,
            encode_header(&Header {
                image_id: live,
                first_segment: [1; 32],
                immutable: true,
            }),
        );
    }

    fn opts(d: &Path) -> Opts {
        Opts {
            third_party_author: None,
            elf: false,
            sandbox: Sandbox::default(),
            log: d.join("logs/v.log"),
            now_ms: 7,
            marks_path: Some(d.join("verified.json")),
        }
    }

    /// The "build" copies the committed artifact, as a faithful rebuild would produce.
    fn good_build(
        _: &Path,
        cfg: &BuildConfig,
        out: &Path,
        _: &Sandbox,
    ) -> Result<PathBuf, SdkError> {
        std::fs::create_dir_all(out).unwrap();
        let p = out.join(format!("{}.bin", cfg.bin));
        std::fs::copy(artifacts().join("registry.bin"), &p).unwrap();
        Ok(p)
    }

    fn run(
        entry_id: [u8; 32],
        live: [u8; 32],
        build: impl Fn(&Path, &BuildConfig, &Path, &Sandbox) -> Result<PathBuf, SdkError>,
    ) -> (Report, tempfile::TempDir) {
        let (c, blobs, d) = (
            MemChain::default(),
            MemBlobs::default(),
            tempfile::tempdir().unwrap(),
        );
        plant(&c, entry(&blobs, entry_id), live);
        let r = verify_with(&cfg(), &c, &blobs, P, &opts(d.path()), build).unwrap();
        (r, d)
    }

    #[test]
    fn verify_match_writes_the_mark() {
        let id = good_id();
        let (r, d) = run(id, id, good_build);
        assert_eq!(
            (r.verdict, r.origin, r.rebuilt_image_id),
            (Verdict::Match, Some(SourceOrigin::Storage), Some(id))
        );
        let m = crate::marks::local_mark_at(&cfg(), &r.entry, id, &d.path().join("verified.json"))
            .unwrap()
            .unwrap();
        assert_eq!((m.at_ms, m.commit.as_str()), (7, "abc"));
        assert_eq!(r.mark, Some(m));
    }

    #[test]
    fn verify_mismatch_records_a_mismatch_not_a_mark() {
        // entry and header agree on an id the source does not rebuild to
        let (r, d) = run([1; 32], [1; 32], good_build);
        assert_eq!(
            (&r.verdict, r.rebuilt_image_id, r.reason),
            (
                &Verdict::Mismatch,
                Some(good_id()),
                Some(Reason::ImageIdDiffers)
            )
        );
        let path = d.path().join("verified.json");
        let m = crate::marks::local_result_at(&cfg(), &r.entry, [1; 32], &path)
            .unwrap()
            .unwrap();
        assert_eq!(
            (m.verdict, m.reason, m.rebuilt_image_id.clone()),
            (
                TrustState::Mismatch,
                Some(Reason::ImageIdDiffers),
                Some(hex::encode(good_id()))
            )
        );
        assert_eq!(r.mark, Some(m));
        // a mismatch is never a match
        let lm = crate::marks::local_mark_at(&cfg(), &r.entry, [1; 32], &path).unwrap();
        assert!(lm.is_none());
    }

    #[test]
    fn verify_elf_differs_is_recorded_with_its_reason() {
        let id = good_id();
        let (c, blobs, d) = (
            MemChain::default(),
            MemBlobs::default(),
            tempfile::tempdir().unwrap(),
        );
        plant(&c, entry(&blobs, id), id);
        // the deployed bytes (one segment of junk, at the header's first_segment) differ from the rebuild
        let mut seg = vec![1u8];
        seg.extend(4u32.to_le_bytes());
        seg.extend(b"junk");
        seg.push(0);
        c.set_state([1; 32], LOADER_ID, seg);
        let o = Opts {
            elf: true,
            ..opts(d.path())
        };
        let r = verify_with(&cfg(), &c, &blobs, P, &o, good_build).unwrap();
        assert_eq!(
            (&r.verdict, r.reason),
            (&Verdict::Mismatch, Some(Reason::ElfDiffers))
        );
        let m = r.mark.unwrap();
        assert_eq!((m.verdict, m.elf), (TrustState::Mismatch, true));
        // a later plain match must not replace it
        let r = verify_with(&cfg(), &c, &blobs, P, &opts(d.path()), good_build).unwrap();
        assert!(r.verdict == Verdict::Match && r.mark.is_none());
        let path = d.path().join("verified.json");
        let kept = crate::marks::local_result_at(&cfg(), &r.entry, id, &path).unwrap();
        assert_eq!(kept, Some(m));
    }

    #[test]
    fn verify_stale_when_header_moved() {
        let id = good_id();
        let (r, d) = run([1; 32], id, |_, _, _, _| {
            panic!("a stale entry is not rebuilt")
        });
        assert_eq!(
            (r.verdict, r.rebuilt_image_id, r.live_image_id),
            (Verdict::Stale, None, id)
        );
        assert!(r.reason.is_none() && r.mark.is_none());
        assert!(
            !d.path().join("verified.json").exists(),
            "stale is never stored"
        );
    }

    /// An entry with no archive and the given URL, planted with matching header.
    fn run_no_archive(url: &str, d: &Path) -> Report {
        let (c, blobs) = (MemChain::default(), MemBlobs::default());
        let mut e = entry(&blobs, [1; 32]);
        e.source_cid = None;
        e.source_sha256 = None;
        e.source_url = url.into();
        plant(&c, e, [1; 32]);
        verify_with(&cfg(), &c, &blobs, P, &opts(d), good_build).unwrap()
    }

    #[test]
    fn verify_source_unavailable_is_recorded_with_its_code() {
        let d = tempfile::tempdir().unwrap();
        let r = run_no_archive("", d.path());
        assert_eq!(
            r.verdict,
            Verdict::SourceUnavailable("source unavailable: no archive and no source_url".into())
        );
        assert_eq!(r.reason, Some(Reason::NoSource));
        let m = r.mark.unwrap();
        assert_eq!(
            (m.verdict, m.reason),
            (TrustState::SourceUnavailable, Some(Reason::NoSource))
        );
        // the detail text is not stored
        let file = std::fs::read_to_string(d.path().join("verified.json")).unwrap();
        assert!(!file.contains("no archive"), "{file}");

        let d = tempfile::tempdir().unwrap();
        let r = run_no_archive("https://example.invalid/r.git", d.path());
        assert_eq!(r.reason, Some(Reason::GitOff));
        assert_eq!(r.mark.unwrap().reason, Some(Reason::GitOff));
    }

    #[test]
    fn verify_build_failed_is_recorded() {
        let (r, d) = run([1; 32], [1; 32], |_, _, _, sb| {
            std::fs::write(sb.log.as_ref().unwrap(), "container output\n").unwrap();
            Err(SdkError::Build("cargo risczero build failed".into()))
        });
        let Verdict::BuildFailed(log) = &r.verdict else {
            panic!("{:?}", r.verdict)
        };
        assert_eq!(log, &d.path().join("logs/v.log"));
        let text = std::fs::read_to_string(log).unwrap();
        assert!(
            text.contains("container output") && text.contains("cargo risczero build failed"),
            "{text}"
        );
        assert!(r.reason.is_none());
        let m = r.mark.unwrap();
        assert_eq!((m.verdict, m.reason), (TrustState::BuildFailed, None));
        let file = std::fs::read_to_string(d.path().join("verified.json")).unwrap();
        assert!(
            !file.contains("risczero") && !file.contains("v.log"),
            "{file}"
        );
    }

    #[test]
    fn verify_failed_run_keeps_an_earlier_match() {
        let id = good_id();
        let (c, blobs, d) = (
            MemChain::default(),
            MemBlobs::default(),
            tempfile::tempdir().unwrap(),
        );
        plant(&c, entry(&blobs, id), id);
        let o = opts(d.path());
        let m = verify_with(&cfg(), &c, &blobs, P, &o, good_build)
            .unwrap()
            .mark
            .unwrap();
        let r = verify_with(&cfg(), &c, &blobs, P, &o, |_, _, _, _| {
            Err(SdkError::Build("boom".into()))
        })
        .unwrap();
        assert!(matches!(r.verdict, Verdict::BuildFailed(_)));
        assert!(r.mark.is_none(), "the record on file was kept");
        let kept =
            crate::marks::local_mark_at(&cfg(), &r.entry, id, &d.path().join("verified.json"))
                .unwrap();
        assert_eq!(kept, Some(m));
    }

    #[test]
    fn verify_third_party_match_has_its_own_slot() {
        let id = good_id();
        let (c, blobs, d) = (
            MemChain::default(),
            MemBlobs::default(),
            tempfile::tempdir().unwrap(),
        );
        let dep = entry(&blobs, id);
        let author: Id = [8; 32];
        plant(&c, dep.clone(), id);
        let o = opts(d.path());
        let path = d.path().join("verified.json");
        let dm = verify_with(&cfg(), &c, &blobs, P, &o, good_build)
            .unwrap()
            .mark
            .unwrap();

        let mut tp = dep;
        tp.kind = Kind::ThirdParty;
        tp.author = registry_core::AccountId(author);
        let addr = registry_core::entry_addr(
            &registry_core::AccountId(REG),
            Kind::ThirdParty,
            &registry_core::AccountId(P),
            &registry_core::AccountId(author),
        );
        c.set_state(addr.0, REG, encode_record(&State::ThirdParty(tp.clone())));
        let o = Opts {
            third_party_author: Some(author),
            now_ms: 9,
            ..opts(d.path())
        };
        let r = verify_with(&cfg(), &c, &blobs, P, &o, good_build).unwrap();
        assert_eq!(r.verdict, Verdict::Match);
        let tm = r.mark.unwrap();
        assert_eq!((tm.verdict, tm.at_ms), (TrustState::Match, 9));
        // both records exist; the deployer's did not move
        let l = |e: &Entry| crate::marks::local_result_at(&cfg(), e, id, &path).unwrap();
        assert_eq!(l(&tp), Some(tm));
        let dep_now = find_entry(&c, &cfg(), Kind::Deployer, P, P)
            .unwrap()
            .unwrap();
        assert_eq!(l(&dep_now), Some(dm));
        let file = std::fs::read_to_string(&path).unwrap();
        assert!(
            file.contains(&format!("{}:{}", hex::encode(P), hex::encode(author))),
            "{file}"
        );
    }

    #[test]
    fn verify_unregistered_and_no_program_are_errors_not_verdicts() {
        let (c, blobs, d) = (
            MemChain::default(),
            MemBlobs::default(),
            tempfile::tempdir().unwrap(),
        );
        assert!(verify_with(&cfg(), &c, &blobs, P, &opts(d.path()), good_build).is_err());
        let a = AccountRecord {
            layout: LAYOUT,
            canonical: Some(entry(&blobs, [1; 32])),
            tp_head: None,
            tp_count: 0,
            author_head: None,
            author_count: 0,
        };
        c.set_state(P, REG, encode_record(&State::Account(a)));
        assert!(verify_with(&cfg(), &c, &blobs, P, &opts(d.path()), good_build).is_err());
    }
}
