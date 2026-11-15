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
use std::fs;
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
    /// Raw bytes whose SHA-256 matches the manifest. NOT yet safe to show: pass them to
    /// [`store_icon`], which decodes and re-encodes them, and only that file goes to the UI.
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

/// Side limits of an icon in pixels (ADR-29).
pub const ICON_MIN_SIDE: u32 = 64;
pub const ICON_MAX_SIDE: u32 = 256;
/// Decoder allocation cap. A 256 x 256 row buffer is about 1 KiB; the margin is for the inflater.
const ICON_DECODE_BYTES: usize = 1 << 20;
/// A re-encoded icon can be a little larger than its input (another compressor). The raw RGBA
/// image of the largest side is 256 KiB, so this only trips on a bug.
const ICON_OUT_MAX: usize = 320 << 10;
const PNG_MAGIC: [u8; 8] = *b"\x89PNG\r\n\x1a\n";

/// The icon check (ADR-29, trust boundary). `bytes` is hash-checked but untrusted. Returns a new PNG
/// that this function's own encoder wrote: the first frame, 8 bits a channel, grayscale, gray
/// with alpha, RGB or RGBA (a palette becomes RGB or RGBA, 16 bits are cut to 8), not interlaced,
/// and no chunk but IHDR, IDAT and IEND, so no text, profile, EXIF or animation survives.
///
/// The declared size is read from the header and checked before the decoder runs, so a tiny
/// file that declares a huge image allocates nothing. The caller's MIME is not an input: the
/// signature decides. Every failure is the one `Invalid` kind (too large for the input cap),
/// with no error text.
pub fn icon_png(bytes: &[u8], min: u32, max: u32) -> Result<Vec<u8>, Failure> {
    if bytes.len() > ICON_MAX {
        return Err(Failure::TooLarge);
    }
    // 8 signature + 4 length + "IHDR" + width + height.
    let side = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
    if bytes.len() < 24 || bytes[..8] != PNG_MAGIC || bytes[8..16] != *b"\0\0\0\x0dIHDR" {
        return Err(Failure::Invalid);
    }
    let (w, h) = (side(16), side(20));
    if w != h || w < min || w > max {
        return Err(Failure::Invalid);
    }
    decode_encode(bytes, w).ok_or(Failure::Invalid)
}

fn decode_encode(bytes: &[u8], side: u32) -> Option<Vec<u8>> {
    let mut dec = png::Decoder::new_with_limits(
        std::io::Cursor::new(bytes),
        png::Limits {
            bytes: ICON_DECODE_BYTES,
        },
    );
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    // The first frame only: the default image of an animated PNG.
    let info = reader.next_frame(&mut buf).ok()?;
    // Reads the rest of the file: a bad CRC or a missing IEND after the image fails here.
    reader.finish().ok()?;
    if (info.width, info.height) != (side, side) || info.bit_depth != png::BitDepth::Eight {
        return None;
    }
    buf.truncate(info.buffer_size());
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, side, side);
    enc.set_color(info.color_type);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::High);
    let mut w = enc.write_header().ok()?;
    w.write_image_data(&buf).ok()?;
    w.finish().ok()?;
    (out.len() <= ICON_OUT_MAX).then_some(out)
}

/// Decoded icon pixels for a UI that cannot load an image URL (A0 spike): 8-bit RGBA, straight
/// alpha, row by row, `side * side * 4` bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rgba {
    pub side: u32,
    pub pixels: Vec<u8>,
}

/// The sizes a reader may ask for.
pub const ICON_SIZES: [u32; 3] = [32, 64, 128];

/// The pixels of a verified icon, at most `max_side` wide, never larger than the source. The
/// input goes through [`icon_png`] first, so only the decoder under limits touches the original
/// bytes; the pixels come from the PNG our own encoder wrote. The scaling is a box filter in
/// integer arithmetic (alpha-weighted, so a clear pixel does not tint its neighbours): the same
/// input gives the same bytes on every machine. Every failure is `Invalid`.
pub fn icon_rgba(raw: &[u8], max_side: u32) -> Result<Rgba, Failure> {
    let png = icon_png(raw, ICON_MIN_SIDE, ICON_MAX_SIDE)?;
    let mut reader = png::Decoder::new_with_limits(
        std::io::Cursor::new(&png),
        png::Limits {
            bytes: ICON_DECODE_BYTES,
        },
    )
    .read_info()
    .map_err(|_| Failure::Invalid)?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or(Failure::Invalid)?];
    let info = reader.next_frame(&mut buf).map_err(|_| Failure::Invalid)?;
    let (side, src) = (info.width as usize, &buf[..info.buffer_size()]);
    let px = |i: usize| -> [u8; 4] {
        match info.color_type {
            png::ColorType::Grayscale => [src[i], src[i], src[i], 255],
            png::ColorType::GrayscaleAlpha => [src[2 * i], src[2 * i], src[2 * i], src[2 * i + 1]],
            png::ColorType::Rgb => [src[3 * i], src[3 * i + 1], src[3 * i + 2], 255],
            _ => [src[4 * i], src[4 * i + 1], src[4 * i + 2], src[4 * i + 3]],
        }
    };
    if side * side * bytes_per_pixel(info.color_type) != src.len() {
        return Err(Failure::Invalid);
    }
    let out = (max_side as usize).min(side);
    let mut pixels = Vec::with_capacity(out * out * 4);
    for y in 0..out {
        let (y0, y1) = span(y, side, out);
        for x in 0..out {
            let (x0, x1) = span(x, side, out);
            let (mut a, mut r, mut g, mut b) = (0u64, 0u64, 0u64, 0u64);
            for sy in y0..y1 {
                for sx in x0..x1 {
                    let [pr, pg, pb, pa] = px(sy * side + sx);
                    let pa = u64::from(pa);
                    a += pa;
                    r += u64::from(pr) * pa;
                    g += u64::from(pg) * pa;
                    b += u64::from(pb) * pa;
                }
            }
            let n = ((y1 - y0) * (x1 - x0)) as u64;
            let un = |c: u64| ((c + a / 2).checked_div(a).unwrap_or(0)) as u8;
            pixels.extend_from_slice(&[un(r), un(g), un(b), ((a + n / 2) / n) as u8]);
        }
    }
    Ok(Rgba {
        side: out as u32,
        pixels,
    })
}

fn bytes_per_pixel(c: png::ColorType) -> usize {
    match c {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        _ => 4,
    }
}

/// The source rows (or columns) that destination index `i` covers when `src` shrinks to `dst`.
fn span(i: usize, src: usize, dst: usize) -> (usize, usize) {
    let lo = i * src / dst;
    (lo, ((i + 1) * src).div_ceil(dst).clamp(lo + 1, src))
}

/// Check and re-encode a verified icon ([`Icon::Verified`]) and write it, atomically, to
/// [`icon_path`] for this listing hash. Only the returned file goes to a UI.
pub fn store_icon(dir: &Path, listing_sha: &[u8; 32], raw: &[u8]) -> Result<PathBuf, Failure> {
    let png = icon_png(raw, ICON_MIN_SIDE, ICON_MAX_SIDE)?;
    let file = icon_path(dir, listing_sha);
    // Write then rename, like the blob cache: a reader never sees half a file.
    let tmp = file.with_extension(format!("tmp{}", std::process::id()));
    let done = fs::create_dir_all(dir).is_ok()
        && fs::write(&tmp, &png).is_ok()
        && fs::rename(&tmp, &file).is_ok();
    if !done {
        let _ = fs::remove_file(&tmp);
        return Err(Failure::StorageUnavailable);
    }
    Ok(file)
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

    // ---- the icon check -------------------------------------------------------------------

    use png::{BitDepth, ColorType};

    /// A PNG from the png encoder. `f` can set more on the encoder (palette, text, animation).
    fn enc(
        w: u32,
        h: u32,
        color: ColorType,
        depth: BitDepth,
        data: &[u8],
        f: impl FnOnce(&mut png::Encoder<&mut Vec<u8>>),
    ) -> Vec<u8> {
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, w, h);
        e.set_color(color);
        e.set_depth(depth);
        f(&mut e);
        let mut wr = e.write_header().unwrap();
        wr.write_image_data(data).unwrap();
        wr.finish().unwrap();
        out
    }

    /// A pixel pattern that does not compress to nothing but stays small.
    fn px(n: usize) -> Vec<u8> {
        (0..n).map(|i| (i * 7 + i / 5) as u8).collect()
    }

    fn rgba(side: u32) -> Vec<u8> {
        enc(
            side,
            side,
            ColorType::Rgba,
            BitDepth::Eight,
            &px(side as usize * side as usize * 4),
            |_| {},
        )
    }

    fn chunk(ty: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut v = (data.len() as u32).to_be_bytes().to_vec();
        v.extend_from_slice(ty);
        v.extend_from_slice(data);
        let mut h = crc32fast::Hasher::new();
        h.update(ty);
        h.update(data);
        v.extend_from_slice(&h.finalize().to_be_bytes());
        v
    }

    fn zlib(raw: &[u8]) -> Vec<u8> {
        use std::io::Write;
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
        z.write_all(raw).unwrap();
        z.finish().unwrap()
    }

    /// A PNG from raw parts. `ihdr_depth_color_interlace` follows the width and height.
    fn raw_png(w: u32, h: u32, tail: [u8; 5], idat_raw: &[u8]) -> Vec<u8> {
        let mut ihdr = w.to_be_bytes().to_vec();
        ihdr.extend_from_slice(&h.to_be_bytes());
        ihdr.extend_from_slice(&tail);
        let mut v = PNG_MAGIC.to_vec();
        v.extend(chunk(b"IHDR", &ihdr));
        v.extend(chunk(b"IDAT", &zlib(idat_raw)));
        v.extend(chunk(b"IEND", b""));
        v
    }

    /// Chunk types in file order.
    fn names(png: &[u8]) -> Vec<[u8; 4]> {
        let mut at = 8;
        let mut v = vec![];
        while at < png.len() {
            let len = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
            v.push(png[at + 4..at + 8].try_into().unwrap());
            at += 12 + len;
        }
        v
    }

    /// Decode with the plain decoder: (color, depth, w, h, pixels).
    fn decode(png: &[u8]) -> (ColorType, BitDepth, u32, u32, Vec<u8>) {
        let mut r = png::Decoder::new(std::io::Cursor::new(png))
            .read_info()
            .unwrap();
        let mut b = vec![0; r.output_buffer_size().unwrap()];
        let i = r.next_frame(&mut b).unwrap();
        (i.color_type, i.bit_depth, i.width, i.height, b)
    }

    fn check(b: &[u8]) -> Result<Vec<u8>, Failure> {
        icon_png(b, ICON_MIN_SIDE, ICON_MAX_SIDE)
    }

    #[test]
    fn listing_icon_accepts_64_128_256_and_keeps_the_pixels() {
        for side in [64, 128, 256] {
            let src = rgba(side);
            assert!(src.len() <= ICON_MAX, "{side}: test image over the cap");
            let out = check(&src).unwrap();
            let (c, d, w, h, got) = decode(&out);
            assert_eq!((c, d, w, h), (ColorType::Rgba, BitDepth::Eight, side, side));
            assert_eq!(got, px(side as usize * side as usize * 4));
        }
    }

    #[test]
    fn listing_icon_refuses_wrong_sizes() {
        assert_eq!(check(&rgba(63)), Err(Failure::Invalid));
        // a flat 257 x 257 image is small enough to pass the byte cap
        let flat = |w, h| {
            enc(
                w,
                h,
                ColorType::Rgb,
                BitDepth::Eight,
                &vec![9; w as usize * h as usize * 3],
                |_| {},
            )
        };
        assert!(flat(257, 257).len() < ICON_MAX);
        assert_eq!(check(&flat(257, 257)), Err(Failure::Invalid));
        assert!(check(&flat(256, 256)).is_ok());
        // not square
        assert_eq!(check(&flat(64, 128)), Err(Failure::Invalid));
        assert_eq!(check(&flat(128, 64)), Err(Failure::Invalid));
    }

    #[test]
    fn listing_icon_size_cap_comes_before_any_parse() {
        let mut big = rgba(64);
        big.resize(ICON_MAX + 1, 0);
        assert_eq!(check(&big), Err(Failure::TooLarge));
        // the cap itself is fine for the size rule (trailing zeros then fail as data after IEND or pass)
        assert_ne!(check(&big[..ICON_MAX]), Err(Failure::TooLarge));
    }

    #[test]
    fn listing_icon_refuses_truncated_and_bad_crc_and_trailing_junk() {
        let ok = rgba(64);
        for cut in [0, 7, 8, 23, 33, ok.len() / 2, ok.len() - 13, ok.len() - 1] {
            assert_eq!(check(&ok[..cut]), Err(Failure::Invalid), "cut at {cut}");
        }
        // flip a bit in the CRC of the IDAT chunk
        let at = 8 + 25; // after the signature and IHDR (4 + 4 + 13 + 4)
        let len = u32::from_be_bytes(ok[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!(&ok[at + 4..at + 8], b"IDAT");
        let mut bad = ok.clone();
        bad[at + 8 + len] ^= 1;
        assert_eq!(check(&bad), Err(Failure::Invalid));
        // and in the image data itself
        let mut bad = ok.clone();
        bad[at + 12] ^= 0x40;
        assert_eq!(check(&bad), Err(Failure::Invalid));
        // a bad CRC on the IHDR
        let mut bad = ok.clone();
        bad[29] ^= 1;
        assert_eq!(check(&bad), Err(Failure::Invalid));
    }

    #[test]
    fn listing_icon_sniffs_the_bytes_not_the_declared_type() {
        let ok = rgba(64);
        let mut magic = ok.clone();
        magic[1] = b'X';
        let jpeg = [&b"\xff\xd8\xff\xe0\0\x10JFIF\0"[..], &[0; 400]].concat();
        let svg =
            br#"<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128"><rect/></svg>"#;
        let gif = [&b"GIF89a\x40\0\x40\0"[..], &[0; 400]].concat();
        let webp = [&b"RIFF\x20\0\0\0WEBPVP8 "[..], &[0; 400]].concat();
        for bad in [&magic[..], &jpeg, svg, &gif, &webp, b""] {
            assert_eq!(check(bad), Err(Failure::Invalid));
            // and the path the UI uses writes nothing
            let d = tempfile::tempdir().unwrap();
            assert_eq!(store_icon(d.path(), &[1; 32], bad), Err(Failure::Invalid));
            assert_eq!(fs::read_dir(d.path()).unwrap().count(), 0);
        }
    }

    #[test]
    fn listing_icon_declared_huge_size_allocates_nothing() {
        // 2^31 x 2^31 declared, a few dozen bytes of file: refused from the header alone.
        let tiny = raw_png(1 << 31, 1 << 31, [8, 6, 0, 0, 0], &[0; 8]);
        assert!(tiny.len() < 100);
        assert_eq!(check(&tiny), Err(Failure::Invalid));
        let tiny = raw_png(u32::MAX, u32::MAX, [8, 6, 0, 0, 0], &[0; 8]);
        assert_eq!(check(&tiny), Err(Failure::Invalid));
        // a width that is fine and a height that is not
        assert_eq!(
            check(&raw_png(64, 1 << 30, [8, 6, 0, 0, 0], &[0; 8])),
            Err(Failure::Invalid)
        );
        // the decoder's own limit also holds when the header would pass: a 256-wide RGBA row is 1 KiB
        assert!(check(&rgba(256)).is_ok());
    }

    #[test]
    fn listing_icon_inflate_bomb_is_bounded_by_the_image_size() {
        // The decoder stops inflating when the pixel data the header needs is complete (the libpng
        // rule), so a stream of 40 MB of zeros under a legal header costs the work and memory of
        // a 64 x 64 image, and the output is the canonical small image. It is never inflated whole.
        let bomb = raw_png(64, 64, [8, 0, 0, 0, 0], &vec![0; 40 << 20]);
        assert!(bomb.len() <= ICON_MAX, "bomb is {} bytes", bomb.len());
        let out = check(&bomb).unwrap();
        assert!(out.len() < 1024, "output is {} bytes", out.len());
        assert_eq!(decode(&out).4, vec![0; 64 * 64]);
        // a stream that is too short for its header is refused
        assert_eq!(
            check(&raw_png(64, 64, [8, 0, 0, 0, 0], &vec![0; 64 * 63])),
            Err(Failure::Invalid)
        );
        assert_eq!(
            check(&raw_png(256, 256, [8, 6, 0, 0, 0], &[0; 100])),
            Err(Failure::Invalid)
        );
    }

    #[test]
    fn listing_icon_accepts_and_normalizes_every_color_type() {
        let n = 64 * 64;
        let g = px(n);
        let cases: Vec<(&str, Vec<u8>, ColorType, Vec<u8>)> = vec![
            (
                "gray8",
                enc(64, 64, ColorType::Grayscale, BitDepth::Eight, &g, |_| {}),
                ColorType::Grayscale,
                g.clone(),
            ),
            (
                "graya",
                enc(
                    64,
                    64,
                    ColorType::GrayscaleAlpha,
                    BitDepth::Eight,
                    &px(n * 2),
                    |_| {},
                ),
                ColorType::GrayscaleAlpha,
                px(n * 2),
            ),
            (
                "rgb",
                enc(64, 64, ColorType::Rgb, BitDepth::Eight, &px(n * 3), |_| {}),
                ColorType::Rgb,
                px(n * 3),
            ),
            (
                "rgba",
                enc(64, 64, ColorType::Rgba, BitDepth::Eight, &px(n * 4), |_| {}),
                ColorType::Rgba,
                px(n * 4),
            ),
        ];
        for (name, src, color, want) in cases {
            let (c, d, _, _, got) = decode(&check(&src).unwrap());
            assert_eq!((c, d), (color, BitDepth::Eight), "{name}");
            assert_eq!(got, want, "{name}");
        }
        // palette, no alpha: becomes RGB; the index picks the entry
        let idx: Vec<u8> = (0..n).map(|i| (i % 3) as u8).collect();
        let pal = enc(64, 64, ColorType::Indexed, BitDepth::Eight, &idx, |e| {
            e.set_palette(vec![10, 20, 30, 40, 50, 60, 70, 80, 90]);
        });
        let (c, _, _, _, got) = decode(&check(&pal).unwrap());
        assert_eq!(c, ColorType::Rgb);
        assert_eq!(&got[..9], &[10, 20, 30, 40, 50, 60, 70, 80, 90]);
        // palette with tRNS: becomes RGBA
        let pal = enc(64, 64, ColorType::Indexed, BitDepth::Eight, &idx, |e| {
            e.set_palette(vec![10, 20, 30, 40, 50, 60, 70, 80, 90]);
            e.set_trns(vec![255, 128, 0]);
        });
        let (c, _, _, _, got) = decode(&check(&pal).unwrap());
        assert_eq!(c, ColorType::Rgba);
        assert_eq!(&got[..8], &[10, 20, 30, 255, 40, 50, 60, 128]);
        // 1-bit palette (packed): becomes 8-bit RGB
        let packed = vec![0b1010_1010; 64 * 8];
        let pal = enc(64, 64, ColorType::Indexed, BitDepth::One, &packed, |e| {
            e.set_palette(vec![0, 0, 0, 255, 255, 255]);
        });
        let (c, d, _, _, got) = decode(&check(&pal).unwrap());
        assert_eq!((c, d), (ColorType::Rgb, BitDepth::Eight));
        assert_eq!(&got[..6], &[255, 255, 255, 0, 0, 0]);
        // 16-bit RGBA: cut to 8 bits (the high byte)
        let wide: Vec<u8> = (0..n * 4).flat_map(|i| [(i % 251) as u8, 0x7f]).collect();
        let (c, d, _, _, got) = decode(
            &check(&enc(
                64,
                64,
                ColorType::Rgba,
                BitDepth::Sixteen,
                &wide,
                |_| {},
            ))
            .unwrap(),
        );
        assert_eq!((c, d), (ColorType::Rgba, BitDepth::Eight));
        assert_eq!(&got[..4], &[0, 1, 2, 3]);
    }

    #[test]
    fn listing_icon_accepts_an_interlaced_png() {
        // Adam7, 8-bit gray, 64 x 64: the pixel at (x, y) is x ^ (3 * y).
        let v = |x: u32, y: u32| (x ^ (3 * y)) as u8;
        let passes = [
            (0, 0, 8, 8),
            (4, 0, 8, 8),
            (0, 4, 4, 8),
            (2, 0, 4, 4),
            (0, 2, 2, 4),
            (1, 0, 2, 2),
            (0, 1, 1, 2),
        ];
        let mut raw = vec![];
        for (x0, y0, dx, dy) in passes {
            for y in (y0..64).step_by(dy) {
                raw.push(0);
                raw.extend((x0..64).step_by(dx).map(|x| v(x as u32, y as u32)));
            }
        }
        let src = raw_png(64, 64, [8, 0, 0, 0, 1], &raw);
        let (c, _, w, h, got) = decode(&check(&src).unwrap());
        assert_eq!((c, w, h), (ColorType::Grayscale, 64, 64));
        let want: Vec<u8> = (0..64)
            .flat_map(|y| (0..64).map(move |x| v(x, y)))
            .collect();
        assert_eq!(got, want);
        // and the output is not interlaced
        assert_eq!(check(&src).unwrap()[28], 0);
    }

    #[test]
    fn listing_icon_animated_png_gives_the_first_frame() {
        let (f1, f2) = (vec![200u8; 64 * 64 * 4], vec![50u8; 64 * 64 * 4]);
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, 64, 64);
        e.set_color(ColorType::Rgba);
        e.set_depth(BitDepth::Eight);
        e.set_animated(2, 0).unwrap();
        let mut w = e.write_header().unwrap();
        w.write_image_data(&f1).unwrap();
        w.write_image_data(&f2).unwrap();
        w.finish().unwrap();
        let n = names(&out);
        assert!(
            n.contains(b"acTL") && n.contains(b"fdAT"),
            "the fixture is animated"
        );
        let res = check(&out).unwrap();
        let n = names(&res);
        assert!(!n.contains(b"acTL") && !n.contains(b"fcTL") && !n.contains(b"fdAT"));
        let (_, _, _, _, got) = decode(&res);
        assert_eq!(got, f1);
    }

    #[test]
    fn listing_icon_output_has_no_ancillary_chunk() {
        let data = px(64 * 64 * 3);
        let mut src = enc(64, 64, ColorType::Rgb, BitDepth::Eight, &data, |e| {
            e.set_source_gamma(png::ScaledFloat::new(0.45455));
            e.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
            e.set_pixel_dims(Some(png::PixelDimensions {
                xppu: 2835,
                yppu: 2835,
                unit: png::Unit::Meter,
            }));
            e.add_text_chunk("Comment".into(), "a secret".into())
                .unwrap();
            e.add_ztxt_chunk("Author".into(), "somebody".into())
                .unwrap();
        });
        // splice an EXIF chunk and a private chunk in after the IHDR
        let tail = src.split_off(33);
        src.extend(chunk(b"eXIf", b"MM\0*GPS-DATA"));
        src.extend(chunk(b"prVt", b"private"));
        src.extend(tail);
        let n = names(&src);
        for want in [b"gAMA", b"sRGB", b"pHYs", b"tEXt", b"eXIf", b"prVt"] {
            assert!(
                n.contains(want),
                "fixture lacks {}",
                String::from_utf8_lossy(want)
            );
        }
        let out = check(&src).unwrap();
        for n in names(&out) {
            assert!(
                [*b"IHDR", *b"IDAT", *b"IEND"].contains(&n),
                "kept {}",
                String::from_utf8_lossy(&n)
            );
        }
        assert_eq!(names(&out).first(), Some(b"IHDR"));
        assert_eq!(names(&out).last(), Some(b"IEND"));
        for needle in [&b"secret"[..], b"GPS-DATA", b"private", b"somebody"] {
            assert!(!out.windows(needle.len()).any(|w| w == needle));
        }
    }

    #[test]
    fn listing_icon_output_is_deterministic_and_stable() {
        fn rgb(f: impl FnOnce(&mut png::Encoder<&mut Vec<u8>>)) -> Vec<u8> {
            enc(
                128,
                128,
                ColorType::Rgb,
                BitDepth::Eight,
                &px(128 * 128 * 3),
                f,
            )
        }
        let src = rgb(|_| {});
        let a = check(&src).unwrap();
        assert_eq!(a, check(&src).unwrap());
        // the same pixels in another encoding give the same file; and our own output is a fixed point
        let other = rgb(|e| {
            e.set_compression(png::Compression::Balanced);
            e.add_text_chunk("k".into(), "v".into()).unwrap();
        });
        assert_ne!(other, src);
        assert_eq!(check(&other).unwrap(), a);
        assert_eq!(check(&a).unwrap(), a);
    }

    #[test]
    fn listing_store_icon_writes_one_file_at_the_listing_key() {
        let d = tempfile::tempdir().unwrap();
        let sha = [7u8; 32];
        let dir = d.path().join("nested").join("listing");
        let src = rgba(64);
        let p = store_icon(&dir, &sha, &src).unwrap();
        assert_eq!(p, icon_path(&dir, &sha));
        assert_eq!(cached_icon_at(&dir, &sha), Some(p.clone()));
        assert_eq!(fs::read(&p).unwrap(), check(&src).unwrap());
        // no temporary file is left, and a second write gives the same bytes
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        assert_eq!(store_icon(&dir, &sha, &src).unwrap(), p);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        // a bad icon writes nothing, and keeps the old file for another key out of the way
        assert_eq!(
            store_icon(&dir, &[8; 32], b"not a png"),
            Err(Failure::Invalid)
        );
        assert!(cached_icon_at(&dir, &[8; 32]).is_none());
        // a cache directory that cannot be made is one fixed failure, no path in it
        let file = d.path().join("plain");
        fs::write(&file, b"x").unwrap();
        assert_eq!(
            store_icon(&file.join("sub"), &sha, &src),
            Err(Failure::StorageUnavailable)
        );
    }

    #[test]
    fn listing_icon_rgba_scales_down_exactly_and_never_up() {
        // 128 -> 64 -> 32 of a flat colour keeps it, and the side follows the request
        let flat = |side: u32, px4: [u8; 4]| {
            enc(
                side,
                side,
                ColorType::Rgba,
                BitDepth::Eight,
                &px4.repeat(side as usize * side as usize),
                |_| {},
            )
        };
        let big = flat(128, [10, 20, 30, 255]);
        for want in [32, 64, 128] {
            let r = icon_rgba(&big, want).unwrap();
            assert_eq!((r.side, r.pixels.len()), (want, (want * want * 4) as usize));
            assert!(r.pixels.chunks(4).all(|c| c == [10, 20, 30, 255]));
        }
        // a 64 px source asked for 128: not upscaled
        assert_eq!(icon_rgba(&flat(64, [1, 2, 3, 4]), 128).unwrap().side, 64);
        // 2x2 blocks average: two opaque columns, black and white, gives grey 128 (rounded half up)
        let mut checker = Vec::new();
        for _ in 0..128 {
            for x in 0..128 {
                checker.extend_from_slice(if x % 2 == 0 {
                    &[0, 0, 0, 255]
                } else {
                    &[255, 255, 255, 255]
                });
            }
        }
        let c = enc(128, 128, ColorType::Rgba, BitDepth::Eight, &checker, |_| {});
        let r = icon_rgba(&c, 64).unwrap();
        assert!(r.pixels.chunks(4).all(|p| p == [128, 128, 128, 255]));
        // alpha-weighted: a clear pixel does not tint the opaque one next to it
        let mut half = Vec::new();
        for _ in 0..64 {
            for x in 0..64 {
                half.extend_from_slice(if x % 2 == 0 {
                    &[200, 100, 50, 255]
                } else {
                    &[0, 0, 0, 0]
                });
            }
        }
        let h = enc(64, 64, ColorType::Rgba, BitDepth::Eight, &half, |_| {});
        assert!(
            icon_rgba(&h, 32)
                .unwrap()
                .pixels
                .chunks(4)
                .all(|p| p == [200, 100, 50, 128])
        );
        // same input, same bytes; a uneven ratio (100 -> 64 is refused below 64? 100 is fine) is stable
        let odd = enc(
            100,
            100,
            ColorType::Rgb,
            BitDepth::Eight,
            &px(100 * 100 * 3),
            |_| {},
        );
        let (a, b) = (icon_rgba(&odd, 64).unwrap(), icon_rgba(&odd, 64).unwrap());
        assert_eq!((a.side, a.pixels.len()), (64, 64 * 64 * 4));
        assert_eq!(a, b);
    }

    #[test]
    fn listing_icon_rgba_converts_every_colour_type() {
        for (color, n) in [
            (ColorType::Grayscale, 1),
            (ColorType::GrayscaleAlpha, 2),
            (ColorType::Rgb, 3),
            (ColorType::Rgba, 4),
        ] {
            let p = enc(64, 64, color, BitDepth::Eight, &px(64 * 64 * n), |_| {});
            let r = icon_rgba(&p, 64).unwrap();
            assert_eq!(r.pixels.len(), 64 * 64 * 4, "{color:?}");
        }
        // gray: r = g = b, alpha 255
        let g = enc(
            64,
            64,
            ColorType::Grayscale,
            BitDepth::Eight,
            &px(64 * 64),
            |_| {},
        );
        let first = &icon_rgba(&g, 64).unwrap().pixels[..4];
        assert_eq!(first, [0, 0, 0, 255]);
        // not a picture, or a wrong size: the one Invalid kind
        assert_eq!(icon_rgba(b"nope", 64), Err(Failure::Invalid));
        assert_eq!(icon_rgba(&rgba(63), 64), Err(Failure::Invalid));
    }
}
