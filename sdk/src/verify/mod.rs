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
