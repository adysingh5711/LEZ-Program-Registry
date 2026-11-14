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
use crate::marks::{Mark, set_mark, set_mark_at};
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
    /// `verified.json` to write on Match; `None` is the user's default path.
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
        Verdict::Mismatch
    };
    // ponytail: a mark is keyed by program only, so just the deployer entry's claim is stored; a third-party
    // Match is reported but would overwrite the deployer's mark.
    if r.verdict == Verdict::Match && kind == Kind::Deployer {
        r.mark = Some(match &opts.marks_path {
            Some(p) => set_mark_at(cfg, &r.entry, opts.now_ms, p)?,
            None => set_mark(cfg, &r.entry, opts.now_ms)?,
        });
    }
    Ok(r)
}

/// Why `verify` could not reach a verdict from the source side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyError {
    /// No source could be obtained (no archive, git off, node down, git failed).
    SourceUnavailable(String),
    /// A source was obtained but is not what the entry says (hash or commit differs, bad archive).
    SourceMismatch(String),
}

impl std::fmt::Display for VerifyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SourceUnavailable(r) => write!(f, "source unavailable: {r}"),
            Self::SourceMismatch(r) => write!(f, "source does not match the entry: {r}"),
        }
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
    fn verify_mismatch_writes_no_mark() {
        // entry and header agree on an id the source does not rebuild to
        let (r, d) = run([1; 32], [1; 32], good_build);
        assert_eq!(
            (r.verdict, r.rebuilt_image_id),
            (Verdict::Mismatch, Some(good_id()))
        );
        assert!(r.mark.is_none() && !d.path().join("verified.json").exists());
    }

    #[test]
    fn verify_stale_when_header_moved() {
        let id = good_id();
        let (r, _d) = run([1; 32], id, |_, _, _, _| {
            panic!("a stale entry is not rebuilt")
        });
        assert_eq!(
            (r.verdict, r.rebuilt_image_id, r.live_image_id),
            (Verdict::Stale, None, id)
        );
    }

    #[test]
    fn verify_source_unavailable_and_build_failed() {
        let (c, blobs, d) = (
            MemChain::default(),
            MemBlobs::default(),
            tempfile::tempdir().unwrap(),
        );
        let mut e = entry(&blobs, [1; 32]);
        e.source_cid = None;
        e.source_sha256 = None;
        plant(&c, e, [1; 32]);
        let r = verify_with(&cfg(), &c, &blobs, P, &opts(d.path()), good_build).unwrap();
        assert_eq!(
            r.verdict,
            Verdict::SourceUnavailable("source unavailable: no archive and git disabled".into())
        );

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
