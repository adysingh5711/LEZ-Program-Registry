use registry_core::limits::*;
use registry_core::*;

fn fields() -> EntryFields {
    EntryFields {
        name: "counter".into(),
        version: "0.1.0".into(),
        author_label: "Ada".into(),
        description: "A counter.".into(),
        tags: vec!["demo".into()],
        idl_cid: "zDv".into(),
        idl_sha256: [1; 32],
        listing_cid: String::new(),
        listing_sha256: [0; 32],
        image_id: [2; 32],
        source_url: "https://example.org".into(),
        source_commit: "ab".repeat(20),
        source_cid: None,
        source_sha256: None,
        build: BuildConfig {
            builder: "b".into(),
            manifest_path: "m".into(),
            bin: "c".into(),
            features: String::new(),
            locked: true,
        },
    }
}

/// n bytes ok, n+1 bytes fails.
fn edge(n: usize, set: impl Fn(&mut EntryFields, String)) {
    let mut f = fields();
    set(&mut f, "a".repeat(n));
    assert_eq!(validate_fields(&f), Ok(()), "{n} bytes");
    set(&mut f, "a".repeat(n + 1));
    assert!(
        matches!(validate_fields(&f), Err(LimitError::TooLong(_))),
        "{} bytes",
        n + 1
    );
}

#[test]
fn limits_valid_baseline() {
    assert_eq!(validate_fields(&fields()), Ok(()));
}

#[test]
fn limits_string_boundaries() {
    edge(VERSION, |f, s| f.version = s);
    edge(AUTHOR_LABEL, |f, s| f.author_label = s);
    edge(DESCRIPTION, |f, s| f.description = s);
    edge(IDL_CID, |f, s| f.idl_cid = s);
    edge(SOURCE_URL, |f, s| f.source_url = s);
    edge(SOURCE_COMMIT, |f, s| f.source_commit = s);
    edge(SOURCE_CID, |f, s| f.source_cid = Some(s));
    edge(BUILDER, |f, s| f.build.builder = s);
    edge(MANIFEST_PATH, |f, s| f.build.manifest_path = s);
    edge(BIN, |f, s| f.build.bin = s);
    edge(FEATURES, |f, s| f.build.features = s);
    edge(LISTING_CID, |f, s| f.listing_cid = s);
}

#[test]
fn limits_listing_cid_names_itself() {
    let mut f = fields();
    f.listing_cid = "a".repeat(LISTING_CID + 1);
    assert_eq!(validate_fields(&f), Err(LimitError::TooLong("listing_cid")));
    // empty means no listing; the chain does not tie the hash to the CID
    f.listing_cid.clear();
    f.listing_sha256 = [9; 32];
    assert_eq!(validate_fields(&f), Ok(()));
}

#[test]
fn limits_tags() {
    let mut f = fields();
    f.tags = vec!["t".into(); TAGS];
    assert_eq!(validate_fields(&f), Ok(()));
    f.tags.push("t".into());
    assert_eq!(validate_fields(&f), Err(LimitError::TooLong("tags")));
    f.tags = vec!["a".repeat(TAG)];
    assert_eq!(validate_fields(&f), Ok(()));
    f.tags = vec!["a".repeat(TAG + 1)];
    assert_eq!(validate_fields(&f), Err(LimitError::TooLong("tag")));
}

#[test]
fn limits_required_fields() {
    let mut f = fields();
    f.version.clear();
    assert_eq!(validate_fields(&f), Err(LimitError::Empty("version")));
    let mut f = fields();
    f.description.clear();
    assert_eq!(validate_fields(&f), Err(LimitError::Empty("description")));
}

#[test]
fn limits_limit_is_bytes_not_chars() {
    let mut f = fields();
    f.author_label = "é".repeat(AUTHOR_LABEL / 2);
    assert_eq!(validate_fields(&f), Ok(()));
    f.author_label.push('é');
    assert!(validate_fields(&f).is_err());
}

#[test]
fn limits_name_rule() {
    for ok in ["a", "My Program-1.0", "~ !", "a b"] {
        assert_eq!(check_name(ok), Ok(()), "{ok:?}");
    }
    for bad in [
        "",
        " a",
        "a ",
        " ",
        "tab\there",
        "new\nline",
        "caf\u{e9}",
        "\u{7f}del",
        "\0nul",
    ] {
        assert_eq!(check_name(bad), Err(LimitError::BadName), "{bad:?}");
    }
    assert_eq!(check_name(&"a".repeat(NAME)), Ok(()));
    assert_eq!(check_name(&"a".repeat(NAME + 1)), Err(LimitError::BadName));
}
