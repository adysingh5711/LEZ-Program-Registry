//! Field limits (ADR-01: each is also a doc comment on its field). Byte lengths, not chars.

use crate::msg::EntryFields;
use crate::records::BuildConfig;

pub const NAME: usize = 64;
pub const VERSION: usize = 32;
pub const AUTHOR_LABEL: usize = 64;
pub const DESCRIPTION: usize = 512;
pub const TAGS: usize = 8;
pub const TAG: usize = 24;
pub const IDL_CID: usize = 128;
pub const SOURCE_URL: usize = 200;
pub const SOURCE_COMMIT: usize = 64;
pub const SOURCE_CID: usize = 128;
pub const BUILDER: usize = 96;
pub const MANIFEST_PATH: usize = 128;
pub const BIN: usize = 64;
pub const FEATURES: usize = 128;
pub const LISTING_CID: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitError {
    /// Empty, not printable ASCII, or a leading or trailing space.
    BadName,
    /// A required field is empty (version, description).
    Empty(&'static str),
    /// Field longer than its limit, or too many tags.
    TooLong(&'static str),
}

impl core::fmt::Display for LimitError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::BadName => {
                f.write_str("name must be 1 to 64 printable ASCII bytes, no edge spaces")
            }
            Self::Empty(w) => write!(f, "{w} is required"),
            Self::TooLong(w) => write!(f, "{w} exceeds its limit"),
        }
    }
}

impl std::error::Error for LimitError {}

fn max(s: &str, n: usize, what: &'static str) -> Result<(), LimitError> {
    if s.len() > n {
        Err(LimitError::TooLong(what))
    } else {
        Ok(())
    }
}

fn required(s: &str, n: usize, what: &'static str) -> Result<(), LimitError> {
    if s.is_empty() {
        Err(LimitError::Empty(what))
    } else {
        max(s, n, what)
    }
}

pub fn check_name(s: &str) -> Result<(), LimitError> {
    let ok = !s.is_empty()
        && s.len() <= NAME
        && s.bytes().all(|b| (0x20..=0x7E).contains(&b))
        && !s.starts_with(' ')
        && !s.ends_with(' ');
    if ok { Ok(()) } else { Err(LimitError::BadName) }
}

pub fn check_version(s: &str) -> Result<(), LimitError> {
    required(s, VERSION, "version")
}
pub fn check_author_label(s: &str) -> Result<(), LimitError> {
    max(s, AUTHOR_LABEL, "author_label")
}
pub fn check_description(s: &str) -> Result<(), LimitError> {
    required(s, DESCRIPTION, "description")
}
pub fn check_tags(t: &[String]) -> Result<(), LimitError> {
    if t.len() > TAGS {
        return Err(LimitError::TooLong("tags"));
    }
    t.iter().try_for_each(|s| max(s, TAG, "tag"))
}
pub fn check_idl_cid(s: &str) -> Result<(), LimitError> {
    max(s, IDL_CID, "idl_cid")
}
pub fn check_listing_cid(s: &str) -> Result<(), LimitError> {
    max(s, LISTING_CID, "listing_cid")
}
pub fn check_source(url: &str, commit: &str, cid: Option<&str>) -> Result<(), LimitError> {
    max(url, SOURCE_URL, "source_url")?;
    max(commit, SOURCE_COMMIT, "source_commit")?;
    cid.map_or(Ok(()), |c| max(c, SOURCE_CID, "source_cid"))
}
pub fn check_build(b: &BuildConfig) -> Result<(), LimitError> {
    max(&b.builder, BUILDER, "builder")?;
    max(&b.manifest_path, MANIFEST_PATH, "manifest_path")?;
    max(&b.bin, BIN, "bin")?;
    max(&b.features, FEATURES, "features")
}

pub fn validate_fields(f: &EntryFields) -> Result<(), LimitError> {
    check_name(&f.name)?;
    check_version(&f.version)?;
    check_author_label(&f.author_label)?;
    check_description(&f.description)?;
    check_tags(&f.tags)?;
    check_idl_cid(&f.idl_cid)?;
    check_source(&f.source_url, &f.source_commit, f.source_cid.as_deref())?;
    check_build(&f.build)?;
    check_listing_cid(&f.listing_cid)
}
