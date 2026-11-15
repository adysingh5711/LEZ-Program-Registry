//! The author side of a listing (ADR-29): read the files an author names, check every rule of the
//! format before anything is uploaded, then upload the icon, the screenshots and the canonical
//! manifest. What comes back is the `{cid, sha256}` pair that goes on the entry.
//!
//! Nothing here trusts the author less than the reader does: the same caps and the same icon check
//! run, so a file that would be refused later is refused now, with a plain message.

use crate::error::SdkError;
use crate::idl::{Fetched, fetch_checked};
use crate::listing::{
    CID_MAX, DESCRIPTION_MAX, ICON_MAX, ICON_MAX_SIDE, ICON_MIN_SIDE, LINKS_MAX, Link,
    ListingManifest, MANIFEST_MAX, Pointer, SCREENSHOTS_MAX, SHOT_MAX, Screenshot, TIMEOUT,
    icon_png,
};
use crate::storage::{Blobs, Cid};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

/// Largest screenshot in pixels (ADR-29).
pub const SHOT_MAX_W: u32 = 1600;
pub const SHOT_MAX_H: u32 = 1000;
const PNG_MAGIC: [u8; 8] = *b"\x89PNG\r\n\x1a\n";

/// What an author writes: the `[listing]` table of `lez-registry.toml`, or a small file with the
/// same keys. Paths are relative to the file that holds them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListingSource {
    /// A PNG, square, 64 to 256 px a side, at most 64 KiB.
    pub icon: Option<PathBuf>,
    /// A text file. Or use `description_text`.
    pub description: Option<PathBuf>,
    pub description_text: Option<String>,
    /// At most 6, written `[[listing.link]]`.
    #[serde(default)]
    pub link: Vec<LinkSource>,
    /// At most 4, written `[[listing.screenshot]]`.
    #[serde(default)]
    pub screenshot: Vec<ShotSource>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkSource {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShotSource {
    pub file: PathBuf,
    #[serde(default)]
    pub caption: Option<String>,
}

impl ListingSource {
    /// Read a source file, or a folder that holds `listing.toml` or `lez-registry.toml`. The
    /// keys are the `[listing]` table when there is one, else the top level of the file.
    /// Returns the source and the folder its paths are relative to.
    pub fn load(path: &Path) -> Result<(Self, PathBuf), SdkError> {
        let file = if path.is_dir() {
            ["listing.toml", "lez-registry.toml"]
                .iter()
                .map(|n| path.join(n))
                .find(|p| p.is_file())
                .ok_or_else(|| {
                    SdkError::Config(format!(
                        "listing: {} has no listing.toml or lez-registry.toml",
                        path.display()
                    ))
                })?
        } else {
            path.to_path_buf()
        };
        let text = fs::read_to_string(&file)
            .map_err(|e| SdkError::Config(format!("listing: {}: {e}", file.display())))?;
        let bad = |e: toml::de::Error| {
            SdkError::Config(format!("listing: {}: {}", file.display(), e.message()))
        };
        let mut table: toml::Table = toml::from_str(&text).map_err(bad)?;
        let value = match table.remove("listing") {
            Some(v) => v,
            None => toml::Value::Table(table),
        };
        let src: Self = value.try_into().map_err(bad)?;
        let base = file
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
        Ok((src, base))
    }
}

/// What `check_listing` found. Sizes are of the files the author gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    /// Side in pixels and file size.
    pub icon: Option<(u32, usize)>,
    pub description_bytes: usize,
    pub links: usize,
    /// Width, height and file size of each screenshot.
    pub screenshots: Vec<(u32, u32, usize)>,
    /// The manifest with the longest CIDs the chain accepts, so this is an upper bound.
    pub manifest_max_bytes: usize,
}

/// A file read and sized up, ready to upload.
struct Blob {
    bytes: Vec<u8>,
    sha: [u8; 32],
}

/// Every file read and every rule checked. Nothing is uploaded yet.
struct Prepared {
    icon: Option<Blob>,
    shots: Vec<(Blob, Option<String>)>,
    description: Option<String>,
    links: Vec<Link>,
    info: Checked,
}

fn sha(b: &[u8]) -> [u8; 32] {
    Sha256::digest(b).into()
}

/// Width and height from the IHDR bytes, for a file that starts like a PNG.
fn png_dims(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 24 || b[..8] != PNG_MAGIC || b[8..16] != *b"\0\0\0\x0dIHDR" {
        return None;
    }
    let side = |at: usize| u32::from_be_bytes(b[at..at + 4].try_into().unwrap());
    Some((side(16), side(20)))
}

fn bad(m: &ListingManifest) -> Option<String> {
    m.validate().err().map(|e| e.to_string())
}

fn read(base: &Path, rel: &Path, what: &str, problems: &mut Vec<String>) -> Option<Vec<u8>> {
    let p = base.join(rel);
    fs::read(&p)
        .map_err(|e| problems.push(format!("{what}: cannot read {}: {e}", p.display())))
        .ok()
}

/// The icon rules with a message for each, then the same decode check the reader runs.
fn icon_problem(b: &[u8]) -> Option<String> {
    if b.len() > ICON_MAX {
        return Some(format!(
            "icon is {} bytes; the limit is {ICON_MAX}",
            b.len()
        ));
    }
    let Some((w, h)) = png_dims(b) else {
        return Some("icon is not a PNG file (only PNG is accepted)".into());
    };
    if w != h {
        return Some(format!("icon is {w} x {h} pixels; it must be square"));
    }
    if !(ICON_MIN_SIDE..=ICON_MAX_SIDE).contains(&w) {
        return Some(format!(
            "icon is {w} x {h} pixels; each side must be {ICON_MIN_SIDE} to {ICON_MAX_SIDE}"
        ));
    }
    icon_png(b, ICON_MIN_SIDE, ICON_MAX_SIDE)
        .is_err()
        .then(|| "icon is damaged or is not a PNG this version can read".into())
}

// ponytail: a screenshot is checked by its header only (type, size, pixels). The reader draws none
// in this version; add the decode check of `icon_png` when a client does.
fn shot_problem(b: &[u8], n: usize) -> Option<String> {
    if b.len() > SHOT_MAX {
        return Some(format!(
            "screenshot {n} is {} bytes; the limit is {SHOT_MAX}",
            b.len()
        ));
    }
    let Some((w, h)) = png_dims(b) else {
        return Some(format!("screenshot {n} is not a PNG file"));
    };
    (w == 0 || h == 0 || w > SHOT_MAX_W || h > SHOT_MAX_H).then(|| {
        format!("screenshot {n} is {w} x {h} pixels; the limit is {SHOT_MAX_W} x {SHOT_MAX_H}")
    })
}

fn prepare(src: &ListingSource, base: &Path) -> Result<Prepared, Vec<String>> {
    let mut problems = vec![];

    let icon = src.icon.as_deref().and_then(|f| {
        let bytes = read(base, f, "icon", &mut problems)?;
        if let Some(p) = icon_problem(&bytes) {
            problems.push(p);
            return None;
        }
        Some(Blob {
            sha: sha(&bytes),
            bytes,
        })
    });

    let description = match (&src.description, &src.description_text) {
        (Some(_), Some(_)) => {
            problems.push("give description or description_text, not both".into());
            None
        }
        (Some(f), None) => read(base, f, "description", &mut problems).and_then(|b| {
            String::from_utf8(b)
                .map(|s| s.replace("\r\n", "\n").trim_end().to_string())
                .map_err(|_| problems.push("description is not UTF-8 text".into()))
                .ok()
        }),
        (None, t) => t.clone(),
    };
    if let Some(d) = &description {
        if d.len() > DESCRIPTION_MAX {
            problems.push(format!(
                "description is {} bytes; the limit is {DESCRIPTION_MAX}",
                d.len()
            ));
        } else if let Some(e) = bad(&ListingManifest {
            description: Some(d.clone()),
            ..Default::default()
        }) {
            problems.push(e);
        }
    }

    if src.link.len() > LINKS_MAX {
        problems.push(format!(
            "{} links; the limit is {LINKS_MAX}",
            src.link.len()
        ));
    }
    let links: Vec<Link> = src
        .link
        .iter()
        .map(|l| Link {
            label: l.label.clone(),
            url: l.url.clone(),
        })
        .collect();
    for (i, l) in links.iter().enumerate() {
        let one = ListingManifest {
            links: vec![l.clone()],
            ..Default::default()
        };
        if let Some(e) = bad(&one) {
            problems.push(format!("link {}: {e}", i + 1));
        }
    }

    if src.screenshot.len() > SCREENSHOTS_MAX {
        problems.push(format!(
            "{} screenshots; the limit is {SCREENSHOTS_MAX}",
            src.screenshot.len()
        ));
    }
    let mut shots = vec![];
    let mut dims = vec![];
    for (i, s) in src.screenshot.iter().enumerate() {
        let Some(bytes) = read(
            base,
            &s.file,
            &format!("screenshot {}", i + 1),
            &mut problems,
        ) else {
            continue;
        };
        if let Some(p) = shot_problem(&bytes, i + 1) {
            problems.push(p);
            continue;
        }
        let (w, h) = png_dims(&bytes).unwrap_or_default();
        dims.push((w, h, bytes.len()));
        let blob = Blob {
            sha: sha(&bytes),
            bytes,
        };
        let cap = s.caption.clone();
        let one = ListingManifest {
            screenshots: vec![Screenshot {
                cid: "z".into(),
                sha256: hex::encode(blob.sha),
                mime: crate::listing::PNG.into(),
                caption: cap.clone(),
            }],
            ..Default::default()
        };
        if let Some(e) = bad(&one) {
            problems.push(format!("screenshot {}: {e}", i + 1));
        }
        shots.push((blob, cap));
    }

    if src.icon.is_none()
        && description.is_none()
        && src.link.is_empty()
        && src.screenshot.is_empty()
    {
        problems.push("the listing is empty: give an icon, a description or a link".into());
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let info = Checked {
        icon: icon
            .as_ref()
            .and_then(|b| png_dims(&b.bytes).map(|(w, _)| (w, b.bytes.len()))),
        description_bytes: description.as_ref().map_or(0, String::len),
        links: links.len(),
        screenshots: dims,
        manifest_max_bytes: 0,
    };
    let mut p = Prepared {
        icon,
        shots,
        description,
        links,
        info,
    };
    // The size with the longest CIDs the chain takes: the worst case a push could make.
    let long = "z".repeat(CID_MAX);
    let m = p
        .manifest(|_| Ok(Some(long.clone())))
        .map_err(|e| vec![e.to_string()])?
        .expect("every CID is given");
    match m.to_canonical() {
        Ok(c) => p.info.manifest_max_bytes = c.len(),
        Err(e) => return Err(vec![e.to_string()]),
    }
    Ok(p)
}

impl Prepared {
    /// The manifest, with the CID of each file from `cid`. `Ok(None)` when `cid` does not know one
    /// yet (a dry run that uploads nothing).
    fn manifest(
        &self,
        mut cid: impl FnMut(&Blob) -> Result<Option<Cid>, SdkError>,
    ) -> Result<Option<ListingManifest>, SdkError> {
        let mut m = ListingManifest {
            description: self.description.clone(),
            links: self.links.clone(),
            ..Default::default()
        };
        if let Some(b) = &self.icon {
            let Some(c) = cid(b)? else { return Ok(None) };
            m.icon = Some(Pointer::new(&c, &b.sha));
        }
        for (b, caption) in &self.shots {
            let Some(c) = cid(b)? else { return Ok(None) };
            m.screenshots.push(Screenshot {
                cid: c,
                sha256: hex::encode(b.sha),
                mime: crate::listing::PNG.into(),
                caption: caption.clone(),
            });
        }
        Ok(Some(m))
    }
}

fn config(problems: Vec<String>) -> SdkError {
    SdkError::Config(format!("listing: {}", problems.join("\nlisting: ")))
}

fn manifest_err(e: crate::listing::ManifestError) -> SdkError {
    SdkError::Config(format!("listing: {e}"))
}

/// Offline. Reads the files and runs every cap and the icon check. `Err` holds one line for each
/// problem, so an author sees all of them at once.
pub fn check_listing(src: &ListingSource, base: &Path) -> Result<Checked, SdkError> {
    prepare(src, base).map(|p| p.info).map_err(config)
}

/// Offline. Check a manifest file as a reader would: the caps, the version, the links, the pointers.
/// The files it names are not fetched. Returns the manifest.
pub fn check_manifest(bytes: &[u8]) -> Result<ListingManifest, SdkError> {
    ListingManifest::parse(bytes).map_err(manifest_err)
}

/// Check, upload each file, build the canonical manifest and upload it. Returns the CID of the
/// manifest and the SHA-256 of its canonical bytes: the pair the entry holds. A bad icon fails
/// here, before the first upload.
pub fn publish_listing(
    blobs: &dyn Blobs,
    src: &ListingSource,
    base: &Path,
) -> Result<(Cid, [u8; 32]), SdkError> {
    let p = prepare(src, base).map_err(config)?;
    let m = p
        .manifest(|b| blobs.put(&b.bytes).map(Some).map_err(Into::into))?
        .expect("every CID is given");
    put_manifest(blobs, &m)
}

fn put_manifest(blobs: &dyn Blobs, m: &ListingManifest) -> Result<(Cid, [u8; 32]), SdkError> {
    let bytes = m.to_canonical().map_err(manifest_err)?;
    let c = blobs.put(&bytes)?;
    if c.len() > CID_MAX {
        return Err(SdkError::Storage(format!(
            "the storage node gave a CID of {} bytes; the entry holds at most {CID_MAX}",
            c.len()
        )));
    }
    Ok((c, sha(&bytes)))
}

/// What to do with the listing pair of an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListingChange {
    /// Say nothing: the entry keeps what it has.
    Leave,
    Set(Cid, [u8; 32]),
    /// An empty CID. The author takes the listing back.
    Clear,
}

/// What a dry run uses for a pointer it cannot know without uploading: a CID as long as a real one,
/// so the fee quote is close.
pub const PLACEHOLDER_CID: &str = "zDvZRwzmListingNotUploadedYetListingNotUploadedYetXXXXXXXXXXX";

/// The pointer change `apply` wants for this source, given what the entry holds now (`current`).
///
/// The hash of the canonical manifest decides. Files already named by the current manifest keep
/// their CID, so an unchanged listing gives the same manifest, the same hash, and `Leave`.
/// A file that is new is uploaded, unless `dry`: then nothing is uploaded, and a change that
/// needs an upload comes back as `Set` with [`PLACEHOLDER_CID`] (and a zero hash if the hash is not
/// known). `cache` is the blob cache folder for reading the current manifest.
pub fn plan_listing(
    blobs: Option<&dyn Blobs>,
    src: &ListingSource,
    base: &Path,
    current: Option<(&str, [u8; 32])>,
    cache: Option<&Path>,
    dry: bool,
) -> Result<ListingChange, SdkError> {
    let p = prepare(src, base).map_err(config)?;
    let (cur_cid, cur_sha) = current.filter(|(c, _)| !c.is_empty()).unzip();
    let known: Vec<Pointer> = match (cur_cid, cur_sha) {
        (Some(c), Some(h)) => {
            match fetch_checked(blobs, c, &h, cache, MANIFEST_MAX, TIMEOUT, false) {
                Fetched::Bytes(b) => ListingManifest::parse(&b).ok().map_or(vec![], |m| {
                    let shots = m.screenshots.into_iter().map(|s| Pointer {
                        cid: s.cid,
                        sha256: s.sha256,
                        mime: s.mime,
                    });
                    m.icon.into_iter().chain(shots).collect()
                }),
                _ => vec![],
            }
        }
        _ => vec![],
    };
    let m = p.manifest(|b| {
        let hex = hex::encode(b.sha);
        if let Some(k) = known.iter().find(|k| k.sha256 == hex) {
            return Ok(Some(k.cid.clone()));
        }
        if dry {
            return Ok(None);
        }
        let blobs = blobs.ok_or_else(|| SdkError::Storage("no storage client".into()))?;
        Ok(Some(blobs.put(&b.bytes)?))
    })?;
    let set_placeholder = |sha| ListingChange::Set(PLACEHOLDER_CID.into(), sha);
    let Some(m) = m else {
        return Ok(set_placeholder([0; 32]));
    };
    let new = sha(&m.to_canonical().map_err(manifest_err)?);
    if cur_sha == Some(new) {
        return Ok(ListingChange::Leave);
    }
    if dry {
        return Ok(set_placeholder(new));
    }
    let blobs = blobs.ok_or_else(|| SdkError::Storage("no storage client".into()))?;
    let (c, h) = put_manifest(blobs, &m)?;
    Ok(ListingChange::Set(c, h))
}

impl ListingChange {
    /// Put this change on a patch. `Leave` touches nothing.
    pub fn on_patch(&self, p: &mut registry_core::Patch) {
        match self {
            Self::Leave => {}
            Self::Set(c, h) => (p.listing_cid, p.listing_sha256) = (Some(c.clone()), Some(*h)),
            Self::Clear => (p.listing_cid, p.listing_sha256) = (Some(String::new()), Some([0; 32])),
        }
    }

    /// The pair a new entry starts with. `Leave` and `Clear` both mean "no listing".
    pub fn for_register(&self) -> (String, [u8; 32]) {
        match self {
            Self::Set(c, h) => (c.clone(), *h),
            _ => (String::new(), [0; 32]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::listing::{Icon, fetch_listing_at};
    use crate::storage::{BlobError, MemBlobs};
    use std::cell::Cell;
    use std::time::Duration;

    /// A node that counts uploads.
    #[derive(Default)]
    struct Count(MemBlobs, Cell<u32>);
    impl Blobs for Count {
        fn put(&self, b: &[u8]) -> Result<Cid, BlobError> {
            self.1.set(self.1.get() + 1);
            self.0.put(b)
        }
        fn get(&self, c: &str, m: usize, t: Duration) -> Result<Vec<u8>, BlobError> {
            self.0.get(c, m, t)
        }
        fn pin(&self, c: &str) -> Result<(), BlobError> {
            self.0.pin(c)
        }
    }

    fn png_of(w: u32, h: u32) -> Vec<u8> {
        let mut out = vec![];
        let mut e = png::Encoder::new(&mut out, w, h);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        let mut wr = e.write_header().unwrap();
        wr.write_image_data(&vec![200; (w * h * 4) as usize])
            .unwrap();
        wr.finish().unwrap();
        out
    }

    /// A folder with a valid icon, a description file and one screenshot.
    fn dir() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("icon.png"), png_of(128, 128)).unwrap();
        fs::write(d.path().join("shot.png"), png_of(800, 600)).unwrap();
        fs::write(d.path().join("about.txt"), "Line one\r\nLine two\n").unwrap();
        d
    }

    fn src() -> ListingSource {
        ListingSource {
            icon: Some("icon.png".into()),
            description: Some("about.txt".into()),
            link: vec![LinkSource {
                label: "Docs".into(),
                url: "https://example.org/docs".into(),
            }],
            screenshot: vec![ShotSource {
                file: "shot.png".into(),
                caption: Some("Home".into()),
            }],
            ..Default::default()
        }
    }

    /// The problems, one per line.
    fn errs(r: Result<Checked, SdkError>) -> String {
        match r.unwrap_err() {
            SdkError::Config(m) => m,
            e => panic!("{e}"),
        }
    }

    #[test]
    fn publish_uploads_the_files_and_the_canonical_manifest() {
        let (d, n) = (dir(), Count::default());
        let (cid, h) = publish_listing(&n, &src(), d.path()).unwrap();
        assert_eq!(n.1.get(), 3, "icon, screenshot, manifest");
        let l = fetch_listing_at(Some(&n), &cid, &h, None).unwrap().unwrap();
        let icon = fs::read(d.path().join("icon.png")).unwrap();
        assert_eq!(l.icon, Icon::Verified(icon));
        assert_eq!(
            l.manifest.description.as_deref(),
            Some("Line one\nLine two")
        );
        assert_eq!(l.manifest.screenshots[0].caption.as_deref(), Some("Home"));
        // The hash is of the canonical bytes, so a reader's check passes and the key order is fixed.
        let bytes = n.get(&cid, 1 << 20, Duration::ZERO).unwrap();
        assert_eq!(h, sha(&bytes));
        assert!(bytes.starts_with(br#"{"description":"#));
        // Same files, same pair.
        assert_eq!(publish_listing(&n, &src(), d.path()).unwrap(), (cid, h));
    }

    #[test]
    fn a_bad_icon_fails_before_any_upload_with_a_plain_message() {
        let d = dir();
        let n = Count::default();
        let cases: [(Vec<u8>, &str); 5] = [
            (png_of(100, 50), "100 x 50 pixels; it must be square"),
            (png_of(32, 32), "each side must be 64 to 256"),
            (png_of(300, 300), "each side must be 64 to 256"),
            (b"\xff\xd8\xff\xe0 jpeg".to_vec(), "not a PNG file"),
            (vec![0; ICON_MAX + 1], "the limit is 65536"),
        ];
        for (bytes, want) in cases {
            fs::write(d.path().join("icon.png"), bytes).unwrap();
            let e = publish_listing(&n, &src(), d.path())
                .unwrap_err()
                .to_string();
            assert!(e.contains(want), "{e}");
        }
        // Valid header, damaged body.
        let mut broken = png_of(128, 128);
        broken.truncate(broken.len() - 20);
        fs::write(d.path().join("icon.png"), broken).unwrap();
        let e = errs(check_listing(&src(), d.path()));
        assert!(e.contains("damaged"), "{e}");
        assert_eq!(n.1.get(), 0, "nothing was uploaded");
    }

    #[test]
    fn check_lists_every_problem_and_the_caps() {
        let d = dir();
        let mut s = src();
        s.description = None;
        s.description_text = Some("x".repeat(DESCRIPTION_MAX + 1));
        s.link = (0..7)
            .map(|_| LinkSource {
                label: "L".into(),
                url: "http://insecure.example".into(),
            })
            .collect();
        s.icon = Some("missing.png".into());
        let e = errs(check_listing(&s, d.path()));
        for want in [
            "icon: cannot read",
            "description is 4097 bytes; the limit is 4096",
            "7 links; the limit is 6",
            "link 1: a link is not a valid https URL",
            "link 7: a link is not a valid https URL",
        ] {
            assert!(e.contains(want), "{want} not in {e}");
        }
        assert!(e.lines().count() >= 5 && e.lines().all(|l| l.starts_with("listing: ")));
        // both description keys, a long label and an empty source
        let both = ListingSource {
            description: Some("about.txt".into()),
            description_text: Some("t".into()),
            ..Default::default()
        };
        assert!(errs(check_listing(&both, d.path())).contains("not both"));
        let mut s = src();
        s.link[0].label = "L".repeat(33);
        assert!(errs(check_listing(&s, d.path())).contains("link 1: label is too long"));
        let e = errs(check_listing(&ListingSource::default(), d.path()));
        assert!(e.contains("the listing is empty"), "{e}");
        // screenshots: too big in pixels, not a PNG
        fs::write(d.path().join("shot.png"), png_of(1601, 600)).unwrap();
        assert!(errs(check_listing(&src(), d.path())).contains("limit is 1600 x 1000"));
        fs::write(d.path().join("shot.png"), b"GIF89a").unwrap();
        assert!(errs(check_listing(&src(), d.path())).contains("screenshot 1 is not a PNG"));
    }

    #[test]
    fn check_reports_what_a_reader_will_accept() {
        let d = dir();
        let c = check_listing(&src(), d.path()).unwrap();
        assert_eq!(c.icon.map(|i| i.0), Some(128));
        assert_eq!((c.description_bytes, c.links), (17, 1));
        assert_eq!(
            c.screenshots.iter().map(|s| (s.0, s.1)).collect::<Vec<_>>(),
            [(800, 600)]
        );
        assert!(c.manifest_max_bytes > 0 && c.manifest_max_bytes <= MANIFEST_MAX);
    }

    #[test]
    fn a_manifest_file_is_checked_as_a_reader_would() {
        let n = MemBlobs::default();
        let cid = n.put(&png_of(64, 64)).unwrap();
        let ok = ListingManifest {
            icon: Some(Pointer::new(&cid, &sha(b"x"))),
            ..Default::default()
        };
        assert!(check_manifest(&ok.to_canonical().unwrap()).is_ok());
        let big = format!(r#"{{"v":1,"pad":"{}"}}"#, "x".repeat(MANIFEST_MAX));
        let e = check_manifest(big.as_bytes()).unwrap_err().to_string();
        assert!(e.contains("manifest is over 16384 bytes"), "{e}");
        let e = check_manifest(br#"{"v":2}"#).unwrap_err().to_string();
        assert!(e.contains("version is not 1"), "{e}");
    }

    /// The entry after the chain applies a change (the chain's own patch rule).
    fn after(e: &mut registry_core::Entry, c: &ListingChange) {
        let mut p = registry_core::Patch::default();
        c.on_patch(&mut p);
        registry_core::apply_patch(e, p).unwrap();
    }

    fn blank() -> registry_core::Entry {
        use registry_core::{AccountId, BuildConfig, Kind};
        registry_core::Entry {
            layout: registry_core::LAYOUT,
            kind: Kind::Deployer,
            program: AccountId([5; 32]),
            image_id: [0; 32],
            author: AccountId([1; 32]),
            name: String::new(),
            version: String::new(),
            author_label: String::new(),
            description: String::new(),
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
            registered_at_ms: 0,
            updated_at_ms: 0,
            revision: 0,
            seq: 0,
            prev_global: None,
            prev_by_author: None,
            prev_third_party: None,
        }
    }

    fn plan_for(
        n: &Count,
        s: &ListingSource,
        d: &Path,
        e: &registry_core::Entry,
        dry: bool,
    ) -> ListingChange {
        let cur = Some((e.listing_cid.as_str(), e.listing_sha256));
        plan_listing(Some(n), s, d, cur, None, dry).unwrap()
    }

    #[test]
    fn apply_is_idempotent_by_hash_and_uploads_only_what_changed() {
        let (d, n, mut e) = (dir(), Count::default(), blank());
        // First run: everything is uploaded, the pair is set.
        let first = plan_for(&n, &src(), d.path(), &e, false);
        assert!(matches!(&first, ListingChange::Set(c, _) if !c.is_empty()));
        assert_eq!(n.1.get(), 3);
        after(&mut e, &first);
        // Second run, nothing changed: no change, and no upload at all.
        n.1.set(0);
        assert_eq!(
            plan_for(&n, &src(), d.path(), &e, false),
            ListingChange::Leave
        );
        assert_eq!(n.1.get(), 0);
        // The text changes: only the new manifest is uploaded (files keep their CID).
        let mut s = src();
        s.description = None;
        s.description_text = Some("New text".into());
        let next = plan_for(&n, &s, d.path(), &e, false);
        assert!(matches!(&next, ListingChange::Set(_, h) if *h != e.listing_sha256));
        assert_eq!(n.1.get(), 1);
        after(&mut e, &next);
        assert_eq!(plan_for(&n, &s, d.path(), &e, false), ListingChange::Leave);
        // A new icon is uploaded, and the manifest follows.
        n.1.set(0);
        fs::write(d.path().join("icon.png"), png_of(64, 64)).unwrap();
        assert!(matches!(
            plan_for(&n, &s, d.path(), &e, false),
            ListingChange::Set(..)
        ));
        assert_eq!(n.1.get(), 2);
    }

    #[test]
    fn a_dry_run_uploads_nothing_and_still_sees_an_unchanged_listing() {
        let (d, n, mut e) = (dir(), Count::default(), blank());
        // Nothing on the entry: the change needs uploads, so it is a placeholder.
        let c = plan_for(&n, &src(), d.path(), &e, true);
        assert_eq!(c, ListingChange::Set(PLACEHOLDER_CID.into(), [0; 32]));
        assert!(PLACEHOLDER_CID.len() <= CID_MAX);
        assert_eq!(n.1.get(), 0);
        let real = plan_for(&n, &src(), d.path(), &e, false);
        after(&mut e, &real);
        n.1.set(0);
        // Published and unchanged: a dry run says so, from the node, with no upload.
        assert_eq!(
            plan_for(&n, &src(), d.path(), &e, true),
            ListingChange::Leave
        );
        // Changed text, same files: the hash is known, the CID is not.
        let mut s = src();
        s.description = None;
        s.description_text = Some("Other".into());
        let c = plan_for(&n, &s, d.path(), &e, true);
        assert!(matches!(&c, ListingChange::Set(p, h) if p == PLACEHOLDER_CID && *h != [0; 32]));
        assert_eq!(n.1.get(), 0);
        // No storage and no cache: a dry run reports it will publish; it does not fail.
        let c = plan_listing(
            None,
            &src(),
            d.path(),
            Some((&e.listing_cid, e.listing_sha256)),
            None,
            true,
        )
        .unwrap();
        assert!(matches!(c, ListingChange::Set(..)));
    }

    #[test]
    fn clear_empties_the_pair_and_leave_keeps_it() {
        let (d, n, mut e) = (dir(), Count::default(), blank());
        let set = plan_for(&n, &src(), d.path(), &e, false);
        after(&mut e, &set);
        assert!(!e.listing_cid.is_empty());
        after(&mut e, &ListingChange::Leave);
        assert!(!e.listing_cid.is_empty());
        after(&mut e, &ListingChange::Clear);
        assert_eq!((e.listing_cid.as_str(), e.listing_sha256), ("", [0; 32]));
    }

    #[test]
    fn source_files_load_from_a_table_the_top_level_or_a_folder() {
        let d = dir();
        let body = "icon = \"icon.png\"\n[[link]]\nlabel = \"A\"\nurl = \"https://a.org\"\n";
        fs::write(d.path().join("listing.toml"), body).unwrap();
        let (s, base) = ListingSource::load(d.path()).unwrap();
        assert_eq!(
            (s.icon.as_deref(), s.link.len()),
            (Some(Path::new("icon.png")), 1)
        );
        assert_eq!(base, d.path());
        let f = d.path().join("lez-registry.toml");
        fs::write(&f, "name = \"n\"\n[listing]\ndescription_text = \"hi\"\n").unwrap();
        let (s, _) = ListingSource::load(&f).unwrap();
        assert_eq!(s.description_text.as_deref(), Some("hi"));
        fs::write(&f, "[listing]\nbogus = 1\n").unwrap();
        assert!(
            ListingSource::load(&f)
                .unwrap_err()
                .to_string()
                .contains("bogus")
        );
        assert!(ListingSource::load(&d.path().join("none")).is_err());
    }
}
