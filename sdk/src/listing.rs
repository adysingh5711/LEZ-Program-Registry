//! The listing manifest (ADR-29): the optional picture, text and links an author names on an
//! entry. The entry holds `{cid, sha256}`. The file lives on Logos Storage, and a reader checks
//! the SHA-256 before it parses anything (ADR-21, the IDL rule). Nothing here fetches a URL.
//!
//! A listing never fails a lookup or a list. A reader gets a [`Failure`], one of five kinds
//! with a fixed sentence, and never any error text, path, CID or URL from the network.
//! Two levels: a manifest problem gives no listing, and an icon problem keeps the text.

use crate::idl::{Fetched, blob_cache_dir, depth_ok, fetch_checked};
use crate::storage::{Blobs, canonical_json};
use serde::{Deserialize, Serialize};
use std::env;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Caps from ADR-29. The file caps are enforced before a hash check or a parse.
pub const MANIFEST_MAX: usize = 16 << 10;
pub const ICON_MAX: usize = 64 << 10;
pub const SHOT_MAX: usize = 512 << 10;
pub const DESCRIPTION_MAX: usize = 4096;
pub const LINKS_MAX: usize = 6;
pub const SCREENSHOTS_MAX: usize = 4;
pub const LABEL_MAX: usize = 32;
pub const URL_MAX: usize = 200;
pub const CAPTION_MAX: usize = 80;
pub const CID_MAX: usize = 128;
/// Nesting of the manifest JSON. The format itself needs 3.
pub const MAX_DEPTH: usize = 4;
/// For the manifest and for the icon, each.
pub const TIMEOUT: Duration = Duration::from_secs(5);
pub const PNG: &str = "image/png";

/// Why a manifest is refused. Display text is fixed: nothing from the file is repeated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManifestError {
    TooLarge,
    TooDeep,
    NotJson,
    /// `v` is missing, not an integer, or not 1.
    UnsupportedVersion,
    TooMany(&'static str),
    TooLong(&'static str),
    Empty(&'static str),
    /// A control character, or a character that reorders text.
    BadChar(&'static str),
    /// A CID or SHA-256 that is not well formed, or a type other than `image/png`.
    BadPointer(&'static str),
    BadUrl,
}

impl std::fmt::Display for ManifestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLarge => write!(f, "manifest is over {MANIFEST_MAX} bytes"),
            Self::TooDeep => write!(f, "manifest is nested deeper than {MAX_DEPTH}"),
            Self::NotJson => f.write_str("manifest is not a JSON object of the expected shape"),
            Self::UnsupportedVersion => f.write_str("manifest version is not 1"),
            Self::TooMany(k) => write!(f, "{k} has too many entries"),
            Self::TooLong(k) => write!(f, "{k} is too long"),
            Self::Empty(k) => write!(f, "{k} is empty"),
            Self::BadChar(k) => write!(f, "{k} has a control character"),
            Self::BadPointer(k) => write!(f, "{k} is not a valid pointer"),
            Self::BadUrl => f.write_str("a link is not a valid https URL"),
        }
    }
}
impl std::error::Error for ManifestError {}

/// Why a listing or its icon is not shown. Five kinds, each with a fixed sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// The node does not have the content, or did not give it in time.
    NotFound,
    /// The content is not what the hash says.
    HashMismatch,
    TooLarge,
    /// Right hash, but not a manifest this version reads (not JSON, too deep, a cap, a link,
    /// version other than 1).
    Invalid,
    /// No storage client, or the node is down.
    StorageUnavailable,
}

impl Failure {
    /// The reason code, for the UI to switch on.
    pub fn code(self) -> &'static str {
        match self {
            Self::NotFound => "not-found",
            Self::HashMismatch => "hash-mismatch",
            Self::TooLarge => "too-large",
            Self::Invalid => "invalid",
            Self::StorageUnavailable => "storage-unavailable",
        }
    }
    /// For the manifest. Fixed text (ADR-26 rule).
    pub fn sentence(self) -> &'static str {
        match self {
            Self::NotFound => "The listing file was not found on storage.",
            Self::HashMismatch => {
                "The listing file does not match the hash on chain. It is not shown."
            }
            Self::TooLarge => "The listing file is larger than this version accepts.",
            Self::Invalid => "The listing file is not in a format this version reads.",
            Self::StorageUnavailable => "The listing file is not available from storage now.",
        }
    }
    /// For the icon. The description and links still show.
    pub fn icon_sentence(self) -> &'static str {
        match self {
            Self::NotFound => "The icon is not shown: it was not found on storage.",
            Self::HashMismatch => "The icon is not shown: it does not match its hash.",
            Self::TooLarge => "The icon is not shown: it is larger than this version accepts.",
            Self::Invalid => "The icon is not shown: it is not a picture this version reads.",
            Self::StorageUnavailable => "The icon is not shown: storage is not available now.",
        }
    }
}

/// `Blobs` reports over the cap and missing content as text. Only the kind is kept; the text
/// (which can carry a path or a CID) is dropped here.
fn blob_failure(reason: &str) -> Failure {
    if reason.starts_with("content is ") {
        Failure::TooLarge
    } else if reason == "not found" || reason.ends_with("timed out") {
        Failure::NotFound
    } else {
        Failure::StorageUnavailable
    }
}

/// The bytes if the fetch gave them, else the failure kind.
fn checked(f: Fetched) -> Result<Vec<u8>, Failure> {
    match f {
        Fetched::Bytes(b) => Ok(b),
        Fetched::Unresolvable(r) => Err(blob_failure(&r)),
        Fetched::TooLarge(_) => Err(Failure::TooLarge),
        Fetched::HashMismatch => Err(Failure::HashMismatch),
        Fetched::NotConfigured => Err(Failure::StorageUnavailable),
    }
}

/// A file on storage: where it is, the SHA-256 of its raw bytes, and what it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pointer {
    pub cid: String,
    pub sha256: String,
    #[serde(rename = "type")]
    pub mime: String,
}

impl Pointer {
    /// A pointer to a PNG, for the author side.
    pub fn new(cid: &str, sha256: &[u8; 32]) -> Self {
        Self {
            cid: cid.into(),
            sha256: hex::encode(sha256),
            mime: PNG.into(),
        }
    }
    /// The hash as bytes; `None` unless it is 64 hex digits.
    pub fn hash(&self) -> Option<[u8; 32]> {
        hex::decode(&self.sha256).ok()?.try_into().ok()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub label: String,
    pub url: String,
}

impl Link {
    /// The host to show beside the label: the authority without a port. The URL is shown in
    /// full too, and is never fetched.
    pub fn host(&self) -> &str {
        let rest = self.url.strip_prefix("https://").unwrap_or(&self.url);
        let auth = rest.split(['/', '?', '#']).next().unwrap_or("");
        match auth.rsplit_once(':') {
            Some((h, p)) if p.bytes().all(|b| b.is_ascii_digit()) => h,
            _ => auth,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Screenshot {
    pub cid: String,
    pub sha256: String,
    #[serde(rename = "type")]
    pub mime: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
}

/// Schema version 1. A key a reader does not know is ignored, so later additions need no
/// new version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListingManifest {
    pub v: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Pointer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub screenshots: Vec<Screenshot>,
}

impl Default for ListingManifest {
    fn default() -> Self {
        Self {
            v: 1,
            icon: None,
            description: None,
            links: vec![],
            screenshots: vec![],
        }
    }
}

/// Control characters and characters that reorder text are refused. A newline only where allowed.
fn bad_char(c: char, allow_newline: bool) -> bool {
    if c == '\n' {
        return !allow_newline;
    }
    c.is_control() || matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

fn text(
    field: &'static str,
    s: &str,
    (min, max): (usize, usize),
    allow_newline: bool,
) -> Result<(), ManifestError> {
    if s.len() > max {
        return Err(ManifestError::TooLong(field));
    }
    if s.len() < min {
        return Err(ManifestError::Empty(field));
    }
    if s.chars().any(|c| bad_char(c, allow_newline)) {
        return Err(ManifestError::BadChar(field));
    }
    Ok(())
}

fn pointer(field: &'static str, cid: &str, sha: &str, mime: &str) -> Result<(), ManifestError> {
    let ok = (1..=CID_MAX).contains(&cid.len())
        && cid.bytes().all(|b| b.is_ascii_graphic())
        && sha.len() == 64
        && sha.bytes().all(|b| b.is_ascii_hexdigit())
        && mime == PNG;
    ok.then_some(()).ok_or(ManifestError::BadPointer(field))
}

/// `https://` (lower case), at most 200 bytes, printable ASCII, a host, no user info.
fn url_ok(u: &str) -> bool {
    let Some(rest) = u.strip_prefix("https://") else {
        return false;
    };
    let auth = rest.split(['/', '?', '#']).next().unwrap_or("");
    u.len() <= URL_MAX
        && u.bytes().all(|b| b.is_ascii_graphic())
        && !auth.is_empty()
        && !auth.contains(['@', '\\'])
}

impl ListingManifest {
    /// Every rule of the format. A string over its cap is an error, never trimmed.
    pub fn validate(&self) -> Result<(), ManifestError> {
        if self.v != 1 {
            return Err(ManifestError::UnsupportedVersion);
        }
        if let Some(i) = &self.icon {
            pointer("icon", &i.cid, &i.sha256, &i.mime)?;
        }
        if let Some(d) = &self.description {
            text("description", d, (0, DESCRIPTION_MAX), true)?;
        }
        if self.links.len() > LINKS_MAX {
            return Err(ManifestError::TooMany("links"));
        }
        for l in &self.links {
            text("label", &l.label, (1, LABEL_MAX), false)?;
            if !url_ok(&l.url) {
                return Err(ManifestError::BadUrl);
            }
        }
        if self.screenshots.len() > SCREENSHOTS_MAX {
            return Err(ManifestError::TooMany("screenshots"));
        }
        for s in &self.screenshots {
            pointer("screenshot", &s.cid, &s.sha256, &s.mime)?;
            if let Some(c) = &s.caption {
                text("caption", c, (0, CAPTION_MAX), false)?;
            }
        }
        Ok(())
    }

    /// Read a manifest whose hash has already matched. The caps come before the parse.
    /// A duplicate key is an error (serde refuses it for a known key); an unknown key is ignored.
    pub fn parse(bytes: &[u8]) -> Result<Self, ManifestError> {
        if bytes.len() > MANIFEST_MAX {
            return Err(ManifestError::TooLarge);
        }
        if !depth_ok(bytes, MAX_DEPTH) {
            return Err(ManifestError::TooDeep);
        }
        // serde also reads a struct from a JSON array: only an object is a manifest.
        if bytes.trim_ascii_start().first() != Some(&b'{') {
            return Err(ManifestError::NotJson);
        }
        #[derive(Deserialize)]
        struct Head {
            v: Option<serde_json::Value>,
        }
        let head: Head = serde_json::from_slice(bytes).map_err(|_| ManifestError::NotJson)?;
        // The version first: a later version may change the shape of the other keys.
        if head.v.and_then(|v| v.as_u64()) != Some(1) {
            return Err(ManifestError::UnsupportedVersion);
        }
        let m: Self = serde_json::from_slice(bytes).map_err(|_| ManifestError::NotJson)?;
        m.validate()?;
        Ok(m)
    }

    /// The bytes an author uploads: validated, keys sorted, no whitespace. `listing_sha256` on
    /// the entry is the SHA-256 of exactly these bytes.
    pub fn to_canonical(&self) -> Result<Vec<u8>, ManifestError> {
        self.validate()?;
        let raw = serde_json::to_vec(self).map_err(|_| ManifestError::NotJson)?;
        let canon = canonical_json(&raw).map_err(|_| ManifestError::NotJson)?;
        if canon.len() > MANIFEST_MAX {
            return Err(ManifestError::TooLarge);
        }
        Ok(canon)
    }
}

/// The icon after the hash check, before any decoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Icon {
    /// The manifest names no icon.
    None,
    /// Raw bytes whose SHA-256 matches the manifest. NOT yet safe to show. Hook for the icon check: decode and
    /// re-encode these (`icon_png`), write the result to `icon_path`, and only that file
    /// goes to the UI.
    Verified(Vec<u8>),
    Failed(Failure),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing {
    pub manifest: ListingManifest,
    pub icon: Icon,
}

/// `$XDG_CACHE_HOME/lez-registry/listing`, else `$HOME/.cache/lez-registry/listing`. Next to the
/// blob cache, and shared by every registry: the key is a hash, and equal hash means equal bytes.
pub fn listing_cache_dir(xdg: Option<String>, home: Option<String>) -> Option<PathBuf> {
    Some(blob_cache_dir(xdg, home)?.with_file_name("listing"))
}

/// Where the re-encoded icon of the listing with this on-chain hash lives (the icon check writes it).
pub fn icon_path(dir: &Path, listing_sha: &[u8; 32]) -> PathBuf {
    dir.join(format!("{}.png", hex::encode(listing_sha)))
}

/// The icon file for a listing hash if it is already in the cache: one stat, no fetch, no parse.
pub fn cached_icon(listing_sha: &[u8; 32]) -> Option<PathBuf> {
    let dir = listing_cache_dir(env::var("XDG_CACHE_HOME").ok(), env::var("HOME").ok())?;
    cached_icon_at(&dir, listing_sha)
}

pub fn cached_icon_at(dir: &Path, listing_sha: &[u8; 32]) -> Option<PathBuf> {
    let p = icon_path(dir, listing_sha);
    p.is_file().then_some(p)
}

/// [`fetch_listing_at`] on the user's blob cache.
pub fn fetch_listing(
    blobs: Option<&dyn Blobs>,
    cid: &str,
    sha: &[u8; 32],
) -> Result<Option<Listing>, Failure> {
    let dir = blob_cache_dir(env::var("XDG_CACHE_HOME").ok(), env::var("HOME").ok());
    fetch_listing_at(blobs, cid, sha, dir.as_deref())
}

/// The listing an entry points at. `Ok(None)`: no pointer, and no I/O. `Err`: no listing at all.
/// An icon that fails is in `Listing::icon`; the text still shows. `cache` is the blob cache
/// directory of `fetch_idl_at`: both files are keyed by SHA-256 there and written only after
/// the hash matched. The hash is checked before the manifest is parsed.
pub fn fetch_listing_at(
    blobs: Option<&dyn Blobs>,
    cid: &str,
    sha: &[u8; 32],
    cache: Option<&Path>,
) -> Result<Option<Listing>, Failure> {
    if cid.is_empty() {
        return Ok(None);
    }
    let bytes = checked(fetch_checked(
        blobs,
        cid,
        sha,
        cache,
        MANIFEST_MAX,
        TIMEOUT,
        false,
    ))?;
    let manifest = ListingManifest::parse(&bytes).map_err(|_| Failure::Invalid)?;
    let icon = match &manifest.icon {
        None => Icon::None,
        Some(p) => fetch_icon(blobs, p, cache).map_or_else(Icon::Failed, Icon::Verified),
    };
    Ok(Some(Listing { manifest, icon }))
}

/// The raw bytes of the icon a manifest names, after the size cap and the hash check: the same
/// path as the manifest, with the icon's own cap. The icon check calls this and decodes the result.
pub fn fetch_icon(
    blobs: Option<&dyn Blobs>,
    p: &Pointer,
    cache: Option<&Path>,
) -> Result<Vec<u8>, Failure> {
    let want = p.hash().ok_or(Failure::Invalid)?;
    checked(fetch_checked(
        blobs, &p.cid, &want, cache, ICON_MAX, TIMEOUT, false,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{BlobError, MemBlobs};
    use sha2::{Digest, Sha256};
    use std::fs;

    fn sha(b: &[u8]) -> [u8; 32] {
        Sha256::digest(b).into()
    }

    /// Store raw bytes; return their pointer.
    fn put(m: &MemBlobs, bytes: &[u8]) -> (String, [u8; 32]) {
        (m.put(bytes).unwrap(), sha(bytes))
    }

    fn with_icon(m: &MemBlobs, icon: &[u8]) -> ListingManifest {
        let (cid, h) = put(m, icon);
        ListingManifest {
            icon: Some(Pointer::new(&cid, &h)),
            description: Some("Line one\nLine two".into()),
            links: vec![Link {
                label: "Docs".into(),
                url: "https://example.org:8443/docs?a=1".into(),
            }],
            ..Default::default()
        }
    }

    fn get(m: &MemBlobs, bytes: &[u8], cache: Option<&Path>) -> Result<Option<Listing>, Failure> {
        let (cid, h) = put(m, bytes);
        fetch_listing_at(Some(m), &cid, &h, cache)
    }

    fn invalid(bytes: &[u8]) -> ManifestError {
        ListingManifest::parse(bytes).unwrap_err()
    }

    /// A node that answers every get with one error text.
    struct Down(&'static str);
    impl Blobs for Down {
        fn put(&self, _: &[u8]) -> Result<String, BlobError> {
            Err(BlobError::NotConfigured)
        }
        fn get(&self, _: &str, _: usize, _: Duration) -> Result<Vec<u8>, BlobError> {
            Err(BlobError::Unresolvable(self.0.into()))
        }
        fn pin(&self, _: &str) -> Result<(), BlobError> {
            Err(BlobError::NotConfigured)
        }
    }

    // ---- group 1: the fetch rules

    #[test]
    fn listing_available_with_icon_and_cached_after_the_hash_matches() {
        let (m, d) = (MemBlobs::default(), tempfile::tempdir().unwrap());
        let man = with_icon(&m, b"\x89PNGraw");
        let bytes = man.to_canonical().unwrap();
        let l = get(&m, &bytes, Some(d.path())).unwrap().unwrap();
        assert_eq!(l.manifest, man);
        assert_eq!(l.icon, Icon::Verified(b"\x89PNGraw".to_vec()));
        assert_eq!(l.manifest.links[0].host(), "example.org");
        // both files are in the blob cache under their hash
        assert!(d.path().join(hex::encode(sha(&bytes))).exists());
        assert!(d.path().join(hex::encode(sha(b"\x89PNGraw"))).exists());
    }

    #[test]
    fn listing_cached_copy_needs_no_storage() {
        let (m, d) = (MemBlobs::default(), tempfile::tempdir().unwrap());
        let man = with_icon(&m, b"icon");
        let (cid, h) = put(&m, &man.to_canonical().unwrap());
        assert_eq!(
            fetch_listing_at(None, &cid, &h, Some(d.path())),
            Err(Failure::StorageUnavailable)
        );
        fetch_listing_at(Some(&m), &cid, &h, Some(d.path())).unwrap();
        let l = fetch_listing_at(None, &cid, &h, Some(d.path()))
            .unwrap()
            .unwrap();
        assert_eq!(l.icon, Icon::Verified(b"icon".to_vec()));
        // a corrupt cache file is a miss
        fs::write(d.path().join(hex::encode(h)), b"junk").unwrap();
        assert_eq!(
            fetch_listing_at(None, &cid, &h, Some(d.path())),
            Err(Failure::StorageUnavailable)
        );
    }

    #[test]
    fn listing_hash_mismatch_leaves_no_file_and_is_checked_before_parsing() {
        let (m, d) = (MemBlobs::default(), tempfile::tempdir().unwrap());
        let bytes = ListingManifest::default().to_canonical().unwrap();
        let (cid, _) = put(&m, &bytes);
        assert_eq!(
            fetch_listing_at(Some(&m), &cid, &[7; 32], Some(d.path())),
            Err(Failure::HashMismatch)
        );
        assert_eq!(fs::read_dir(d.path()).unwrap().count(), 0);
        // content that is not JSON at all is a mismatch first, not "invalid"
        let (cid, _) = put(&m, b"not json");
        assert_eq!(
            fetch_listing_at(Some(&m), &cid, &[7; 32], None),
            Err(Failure::HashMismatch)
        );
    }

    #[test]
    fn listing_too_large_manifest_and_icon() {
        let m = MemBlobs::default();
        assert_eq!(
            get(&m, &vec![b' '; MANIFEST_MAX + 1], None),
            Err(Failure::TooLarge)
        );
        // an oversized icon keeps the text
        let man = with_icon(&m, &vec![0; ICON_MAX + 1]);
        let l = get(&m, &man.to_canonical().unwrap(), None)
            .unwrap()
            .unwrap();
        assert_eq!(l.icon, Icon::Failed(Failure::TooLarge));
        assert_eq!(
            l.manifest.description.as_deref(),
            Some("Line one\nLine two")
        );
        // and an icon at exactly the cap is fine
        let man = with_icon(&m, &vec![0; ICON_MAX]);
        let l = get(&m, &man.to_canonical().unwrap(), None)
            .unwrap()
            .unwrap();
        assert!(matches!(l.icon, Icon::Verified(_)));
    }

    #[test]
    fn listing_not_found_and_storage_down() {
        let m = MemBlobs::default();
        assert_eq!(
            fetch_listing_at(Some(&m), "memnope", &[1; 32], None),
            Err(Failure::NotFound)
        );
        let secret = "cannot run /home/alice/bin/logosctl: zDvSECRET";
        let f = fetch_listing_at(Some(&Down(secret)), "c", &[1; 32], None).unwrap_err();
        assert_eq!(f, Failure::StorageUnavailable);
        for s in [f.sentence(), f.icon_sentence()] {
            assert!(!s.contains("alice") && !s.contains("zDv"));
        }
        assert_eq!(
            fetch_listing_at(Some(&Down("download of c timed out")), "c", &[1; 32], None),
            Err(Failure::NotFound)
        );
        assert_eq!(
            fetch_listing_at(
                Some(&Down("content is 9 bytes, cap is 3")),
                "c",
                &[1; 32],
                None
            ),
            Err(Failure::TooLarge)
        );
        assert_eq!(
            fetch_listing_at(None, "c", &[1; 32], None),
            Err(Failure::StorageUnavailable)
        );
    }

    #[test]
    fn listing_no_pointer_does_no_io() {
        struct Never;
        impl Blobs for Never {
            fn put(&self, _: &[u8]) -> Result<String, BlobError> {
                unreachable!()
            }
            fn get(&self, _: &str, _: usize, _: Duration) -> Result<Vec<u8>, BlobError> {
                unreachable!()
            }
            fn pin(&self, _: &str) -> Result<(), BlobError> {
                unreachable!()
            }
        }
        assert_eq!(fetch_listing_at(Some(&Never), "", &[0; 32], None), Ok(None));
    }

    #[test]
    fn listing_failures_have_fixed_distinct_sentences() {
        let all = [
            Failure::NotFound,
            Failure::HashMismatch,
            Failure::TooLarge,
            Failure::Invalid,
            Failure::StorageUnavailable,
        ];
        let mut seen = std::collections::HashSet::new();
        for f in all {
            assert!(seen.insert((f.code(), f.sentence(), f.icon_sentence())));
            assert!(f.sentence().ends_with('.') && f.icon_sentence().starts_with("The icon"));
        }
        assert_eq!(seen.len(), 5);
    }

    // ---- group 2: strict validation

    #[test]
    fn listing_not_json_object_depth_and_version() {
        assert_eq!(invalid(b"not json"), ManifestError::NotJson);
        assert_eq!(invalid(b""), ManifestError::NotJson);
        assert_eq!(invalid(br#"[1]"#), ManifestError::NotJson);
        assert_eq!(
            invalid(br#"{"icon":null}"#),
            ManifestError::UnsupportedVersion
        );
        assert_eq!(invalid(br#"{"v":2}"#), ManifestError::UnsupportedVersion);
        assert_eq!(invalid(br#"{"v":"1"}"#), ManifestError::UnsupportedVersion);
        assert_eq!(invalid(br#"{"v":1.5}"#), ManifestError::UnsupportedVersion);
        // v 2 is refused before its other keys are read, whatever shape they have
        assert_eq!(
            invalid(br#"{"v":2,"icon":"new shape"}"#),
            ManifestError::UnsupportedVersion
        );
        // depth 4 is the cap; 5 is refused, as is far past any parser stack
        assert!(ListingManifest::parse(br#"{"v":1,"x":[[[1]]]}"#).is_ok());
        assert_eq!(invalid(br#"{"v":1,"x":[[[[1]]]]}"#), ManifestError::TooDeep);
        assert_eq!(
            invalid("[".repeat(MANIFEST_MAX).as_bytes()),
            ManifestError::TooDeep
        );
        // brackets inside strings do not count
        assert!(ListingManifest::parse(br#"{"v":1,"x":"[[[[[[[["}"#).is_ok());
        assert_eq!(
            invalid(&vec![b' '; MANIFEST_MAX + 1]),
            ManifestError::TooLarge
        );
    }

    #[test]
    fn listing_every_cap_is_exact() {
        let desc = |n: usize| ListingManifest {
            description: Some("d".repeat(n)),
            ..Default::default()
        };
        assert!(desc(DESCRIPTION_MAX).validate().is_ok());
        assert_eq!(
            desc(DESCRIPTION_MAX + 1).validate(),
            Err(ManifestError::TooLong("description"))
        );
        // the cap is in bytes, not characters
        let two = ListingManifest {
            description: Some("é".repeat(DESCRIPTION_MAX / 2 + 1)),
            ..Default::default()
        };
        assert_eq!(two.validate(), Err(ManifestError::TooLong("description")));

        let link = |label: &str, url: &str| Link {
            label: label.into(),
            url: url.into(),
        };
        let links = |l: Vec<Link>| ListingManifest {
            links: l,
            ..Default::default()
        };
        let ok = link("a", "https://example.org");
        assert!(links(vec![ok.clone(); LINKS_MAX]).validate().is_ok());
        assert_eq!(
            links(vec![ok.clone(); LINKS_MAX + 1]).validate(),
            Err(ManifestError::TooMany("links"))
        );
        let lab = |n: usize| links(vec![link(&"l".repeat(n), "https://e.org")]).validate();
        assert!(lab(LABEL_MAX).is_ok());
        assert_eq!(lab(LABEL_MAX + 1), Err(ManifestError::TooLong("label")));
        assert_eq!(lab(0), Err(ManifestError::Empty("label")));
        let url = |n: usize| {
            let u = format!("https://e.org/{}", "p".repeat(n - "https://e.org/".len()));
            links(vec![link("a", &u)]).validate()
        };
        assert!(url(URL_MAX).is_ok());
        assert_eq!(url(URL_MAX + 1), Err(ManifestError::BadUrl));

        let shot = |c: Option<String>| Screenshot {
            cid: "c".into(),
            sha256: "0".repeat(64),
            mime: PNG.into(),
            caption: c,
        };
        let shots = |s: Vec<Screenshot>| ListingManifest {
            screenshots: s,
            ..Default::default()
        };
        assert!(shots(vec![shot(None); SCREENSHOTS_MAX]).validate().is_ok());
        assert_eq!(
            shots(vec![shot(None); SCREENSHOTS_MAX + 1]).validate(),
            Err(ManifestError::TooMany("screenshots"))
        );
        let cap = |n: usize| shots(vec![shot(Some("c".repeat(n)))]).validate();
        assert!(cap(CAPTION_MAX).is_ok());
        assert_eq!(cap(CAPTION_MAX + 1), Err(ManifestError::TooLong("caption")));

        let icon = |cid: String, sha: &str, mime: &str| {
            ListingManifest {
                icon: Some(Pointer {
                    cid,
                    sha256: sha.into(),
                    mime: mime.into(),
                }),
                ..Default::default()
            }
            .validate()
        };
        let h = "a".repeat(64);
        assert!(icon("c".repeat(CID_MAX), &h, PNG).is_ok());
        let bad = Err(ManifestError::BadPointer("icon"));
        assert_eq!(icon("c".repeat(CID_MAX + 1), &h, PNG), bad);
        assert_eq!(icon(String::new(), &h, PNG), bad);
        assert_eq!(icon("c".into(), &h[1..], PNG), bad);
        assert_eq!(icon("c".into(), &"g".repeat(64), PNG), bad);
        assert_eq!(icon("c".into(), &h, "image/svg+xml"), bad);
        assert_eq!(icon("c".into(), &h, "image/jpeg"), bad);
        assert_eq!(icon("c x".into(), &h, PNG), bad);
    }

    #[test]
    fn listing_links_https_only_and_no_tricks() {
        let url = |u: &str| {
            ListingManifest {
                links: vec![Link {
                    label: "x".into(),
                    url: u.into(),
                }],
                ..Default::default()
            }
            .validate()
        };
        assert!(url("https://example.org").is_ok());
        assert!(url("https://example.org/a?b=c#d").is_ok());
        for bad in [
            "http://example.org",
            "javascript:alert(1)",
            "file:///etc/passwd",
            "ftp://example.org",
            "//example.org",
            "example.org",
            "HTTPS://example.org",
            " https://example.org",
            "https://",
            "https:///path",
            "https://exa mple.org",
            "https://example.org/\u{7f}",
            "https://example.org/\n",
            "https://user@evil.example/",
            "https://example.org\\@evil.example/",
            "https://exämple.org",
        ] {
            assert_eq!(url(bad), Err(ManifestError::BadUrl), "{bad}");
        }
        let l = |u: &str| Link {
            label: "x".into(),
            url: u.into(),
        };
        assert_eq!(l("https://example.org:8443/x").host(), "example.org");
        assert_eq!(l("https://example.org?x=1:2").host(), "example.org");
    }

    #[test]
    fn listing_control_characters_are_refused() {
        let d = |s: &str| {
            ListingManifest {
                description: Some(s.into()),
                ..Default::default()
            }
            .validate()
        };
        assert!(d("a\nb").is_ok());
        for bad in [
            "a\rb",
            "a\tb",
            "a\0b",
            "a\u{1b}[31m",
            "a\u{85}b",
            "a\u{202e}b",
            "a\u{2066}b",
        ] {
            assert_eq!(
                d(bad),
                Err(ManifestError::BadChar("description")),
                "{bad:?}"
            );
        }
        // a newline is only for the description
        let label = ListingManifest {
            links: vec![Link {
                label: "a\nb".into(),
                url: "https://e.org".into(),
            }],
            ..Default::default()
        };
        assert_eq!(label.validate(), Err(ManifestError::BadChar("label")));
        // and through the parser, as a JSON escape
        assert_eq!(
            invalid(br#"{"v":1,"description":"a\u0000b"}"#),
            ManifestError::BadChar("description")
        );
    }

    #[test]
    fn listing_duplicate_known_keys_are_refused() {
        assert_eq!(invalid(br#"{"v":1,"v":1}"#), ManifestError::NotJson);
        assert_eq!(
            invalid(br#"{"v":1,"description":"a","description":"b"}"#),
            ManifestError::NotJson
        );
        assert_eq!(
            invalid(br#"{"v":1,"links":[{"label":"a","label":"b","url":"https://e.org"}]}"#),
            ManifestError::NotJson
        );
    }

    #[test]
    fn listing_wrong_types_are_invalid_not_a_panic() {
        for b in [
            &br#"{"v":1,"description":5}"#[..],
            br#"{"v":1,"links":{}}"#,
            br#"{"v":1,"links":[1]}"#,
            br#"{"v":1,"links":[{"label":"a"}]}"#,
            br#"{"v":1,"icon":"x"}"#,
            br#"{"v":1,"icon":{"cid":"c"}}"#,
            br#"{"v":1,"screenshots":[null]}"#,
        ] {
            assert_eq!(
                invalid(b),
                ManifestError::NotJson,
                "{}",
                String::from_utf8_lossy(b)
            );
        }
        // through the fetch they are all the one kind
        let m = MemBlobs::default();
        assert_eq!(
            get(&m, br#"{"v":1,"links":{}}"#, None),
            Err(Failure::Invalid)
        );
        assert_eq!(get(&m, br#"{"v":2}"#, None), Err(Failure::Invalid));
    }

    // ---- group 3: tolerance and the icon level

    #[test]
    fn listing_unknown_keys_are_ignored() {
        let b = br#"{"v":1,"future":{"a":[1,2]},"description":"hi","links":[{"label":"a","url":"https://e.org","rel":"x"}]}"#;
        let m = ListingManifest::parse(b).unwrap();
        assert_eq!(m.description.as_deref(), Some("hi"));
        assert_eq!(m.links.len(), 1);
        // and an unknown key in the icon object
        let b = format!(
            r#"{{"v":1,"icon":{{"cid":"c","sha256":"{}","type":"image/png","w":64}}}}"#,
            "b".repeat(64)
        );
        assert!(ListingManifest::parse(b.as_bytes()).unwrap().icon.is_some());
    }

    #[test]
    fn listing_icon_problems_keep_the_text() {
        let m = MemBlobs::default();
        let run = |icon: Option<Pointer>| {
            let man = ListingManifest {
                icon,
                description: Some("still here".into()),
                ..Default::default()
            };
            let l = get(&m, &man.to_canonical().unwrap(), None)
                .unwrap()
                .unwrap();
            assert_eq!(l.manifest.description.as_deref(), Some("still here"));
            l.icon
        };
        // not on the node
        assert_eq!(
            run(Some(Pointer::new("memnope", &[1; 32]))),
            Icon::Failed(Failure::NotFound)
        );
        // there, but not the bytes the manifest names
        let (cid, _) = put(&m, b"other");
        assert_eq!(
            run(Some(Pointer::new(&cid, &[1; 32]))),
            Icon::Failed(Failure::HashMismatch)
        );
        // no icon named
        assert_eq!(run(None), Icon::None);
    }

    #[test]
    fn listing_icon_hash_is_checked_before_the_icon_is_returned() {
        let (m, d) = (MemBlobs::default(), tempfile::tempdir().unwrap());
        let (cid, h) = put(&m, b"png bytes");
        let p = Pointer::new(&cid, &h);
        assert_eq!(
            fetch_icon(Some(&m), &p, Some(d.path())).unwrap(),
            b"png bytes"
        );
        let wrong = Pointer::new(&cid, &[9; 32]);
        assert_eq!(
            fetch_icon(Some(&m), &wrong, Some(d.path())),
            Err(Failure::HashMismatch)
        );
        assert!(!d.path().join(hex::encode([9u8; 32])).exists());
        // a pointer that is not 64 hex digits is invalid, with no I/O
        let junk = Pointer {
            sha256: "zz".into(),
            ..p
        };
        assert_eq!(fetch_icon(None, &junk, None), Err(Failure::Invalid));
    }

    // ---- the author side

    #[test]
    fn listing_canonical_form_is_sorted_compact_and_round_trips() {
        let m = with_icon(&MemBlobs::default(), b"i");
        let bytes = m.to_canonical().unwrap();
        let s = std::str::from_utf8(&bytes).unwrap();
        assert!(s.starts_with(r#"{"description":"#) && !s.contains(": ") && !s.contains(", "));
        let at = |k: &str| s.find(&format!("\"{k}\":")).unwrap();
        assert!(
            at("description") < at("icon") && at("icon") < at("links") && at("links") < at("v")
        );
        assert_eq!(ListingManifest::parse(&bytes).unwrap(), m);
        assert_eq!(m.to_canonical().unwrap(), bytes);
        assert_eq!(
            ListingManifest::default().to_canonical().unwrap(),
            br#"{"v":1}"#
        );
    }

    #[test]
    fn listing_serializer_refuses_what_a_reader_refuses() {
        let bad = ListingManifest {
            links: vec![Link {
                label: "a".into(),
                url: "http://e.org".into(),
            }],
            ..Default::default()
        };
        assert_eq!(bad.to_canonical(), Err(ManifestError::BadUrl));
        let v2 = ListingManifest {
            v: 2,
            ..Default::default()
        };
        assert_eq!(v2.to_canonical(), Err(ManifestError::UnsupportedVersion));
        // the worst case the caps allow fits the 16 KiB file
        let full = ListingManifest {
            description: Some("d".repeat(DESCRIPTION_MAX)),
            links: vec![
                Link {
                    label: "l".repeat(LABEL_MAX),
                    url: format!("https://e.org/{}", "p".repeat(URL_MAX - 14)),
                };
                LINKS_MAX
            ],
            screenshots: vec![
                Screenshot {
                    cid: "c".repeat(CID_MAX),
                    sha256: "0".repeat(64),
                    mime: PNG.into(),
                    caption: Some("c".repeat(CAPTION_MAX)),
                };
                SCREENSHOTS_MAX
            ],
            icon: Some(Pointer::new(&"c".repeat(CID_MAX), &[0; 32])),
            ..Default::default()
        };
        let bytes = full.to_canonical().unwrap();
        assert!(bytes.len() <= MANIFEST_MAX, "{}", bytes.len());
        assert_eq!(ListingManifest::parse(&bytes).unwrap(), full);
    }

    #[test]
    fn listing_cache_dirs() {
        assert_eq!(
            listing_cache_dir(Some("/x".into()), Some("/h".into())),
            Some("/x/lez-registry/listing".into())
        );
        assert_eq!(
            listing_cache_dir(None, Some("/h".into())),
            Some("/h/.cache/lez-registry/listing".into())
        );
        assert_eq!(listing_cache_dir(Some(String::new()), None), None);
        let d = tempfile::tempdir().unwrap();
        assert_eq!(cached_icon_at(d.path(), &[3; 32]), None);
        fs::write(icon_path(d.path(), &[3; 32]), b"x").unwrap();
        assert_eq!(
            cached_icon_at(d.path(), &[3; 32]),
            Some(d.path().join(format!("{}.png", "03".repeat(32))))
        );
    }
}
