//! The patchable subset of an entry (ADR-10). `None` leaves a field alone. There is no field for
//! `kind`, `program`, `author`, `name`, `registered_at_ms` or any list pointer, so they cannot change.

use crate::limits::*;
use crate::records::{BuildConfig, Entry};
use borsh::{BorshDeserialize, BorshSerialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Patch {
    /// Max 32 bytes.
    pub version: Option<String>,
    /// Max 512 bytes.
    pub description: Option<String>,
    /// Up to 8 tags. Each max 24 bytes.
    pub tags: Option<Vec<String>>,
    /// Max 64 bytes.
    pub author_label: Option<String>,
    /// Max 128 bytes.
    pub idl_cid: Option<String>,
    pub idl_sha256: Option<[u8; 32]>,
    pub image_id: Option<[u8; 32]>,
    /// Max 200 bytes.
    pub source_url: Option<String>,
    /// Max 64 bytes.
    pub source_commit: Option<String>,
    /// Max 128 bytes. A patch can set the archive, not clear it.
    pub source_cid: Option<String>,
    pub source_sha256: Option<[u8; 32]>,
    pub build: Option<BuildConfig>,
    /// Max 128 bytes. An empty string clears the listing.
    pub listing_cid: Option<String>,
    pub listing_sha256: Option<[u8; 32]>,
}

/// Checks every set field against the limits. Needs no entry, so the author hop can refuse early.
pub fn check_patch(p: &Patch) -> Result<(), LimitError> {
    if let Some(v) = &p.version {
        check_version(v)?;
    }
    if let Some(v) = &p.description {
        check_description(v)?;
    }
    if let Some(v) = &p.tags {
        check_tags(v)?;
    }
    if let Some(v) = &p.author_label {
        check_author_label(v)?;
    }
    if let Some(v) = &p.idl_cid {
        check_idl_cid(v)?;
    }
    check_source(
        p.source_url.as_deref().unwrap_or(""),
        p.source_commit.as_deref().unwrap_or(""),
        p.source_cid.as_deref(),
    )?;
    if let Some(v) = &p.build {
        check_build(v)?;
    }
    if let Some(v) = &p.listing_cid {
        check_listing_cid(v)?;
    }
    Ok(())
}

/// Checks every set field against the limits, then writes them. Nothing is written on error.
/// Revision and `updated_at_ms` are the handler's job.
pub fn apply_patch(e: &mut Entry, p: Patch) -> Result<(), LimitError> {
    check_patch(&p)?;

    macro_rules! set { ($($f:ident),*) => { $( if let Some(v) = p.$f { e.$f = v; } )* }; }
    set!(
        version,
        description,
        tags,
        author_label,
        idl_cid,
        idl_sha256,
        image_id,
        source_url,
        source_commit,
        build,
        listing_cid,
        listing_sha256
    );
    if let Some(v) = p.source_cid {
        e.source_cid = Some(v);
    }
    if let Some(v) = p.source_sha256 {
        e.source_sha256 = Some(v);
    }
    Ok(())
}
