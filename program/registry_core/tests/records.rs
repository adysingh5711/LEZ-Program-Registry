use registry_core::*;

fn id(n: u8) -> AccountId {
    AccountId([n; 32])
}

fn entry(kind: Kind) -> Entry {
    Entry {
        layout: LAYOUT,
        kind,
        program: id(1),
        image_id: [2; 32],
        author: id(3),
        name: "counter".into(),
        version: "0.1.0".into(),
        author_label: "Ada".into(),
        description: "A counter.".into(),
        tags: vec!["demo".into(), "counter".into()],
        idl_cid: "zDvZRwzm".into(),
        idl_sha256: [4; 32],
        listing_cid: "zListing".into(),
        listing_sha256: [7; 32],
        source_url: "https://example.org/counter".into(),
        source_commit: "ab".repeat(20),
        source_cid: Some("zDvZsrc".into()),
        source_sha256: Some([5; 32]),
        build: BuildConfig {
            builder: "risc0-guest-builder:r0.1.91.1".into(),
            manifest_path: "methods/guest/Cargo.toml".into(),
            bin: "counter".into(),
            features: String::new(),
            locked: true,
        },
        registered_at_ms: 10,
        updated_at_ms: 20,
        revision: 1,
        seq: 7,
        prev_global: Some(id(6)),
        prev_by_author: None,
        prev_third_party: None,
    }
}

fn all() -> Vec<State> {
    vec![
        State::Account(AccountRecord {
            layout: LAYOUT,
            canonical: Some(entry(Kind::Deployer)),
            tp_head: Some(id(8)),
            tp_count: 2,
            author_head: None,
            author_count: 0,
        }),
        State::ThirdParty(entry(Kind::ThirdParty)),
        State::Root(Root {
            layout: LAYOUT,
            head: Some(id(9)),
            count: 3,
        }),
    ]
}

#[test]
fn round_trip_and_tags_are_variant_indexes() {
    for (i, s) in all().into_iter().enumerate() {
        let b = encode_record(&s);
        assert_eq!(b[0] as usize, i);
        assert_eq!(b[1], LAYOUT);
        assert_eq!(decode_record(&b), Ok(s));
    }
}

#[test]
fn wrong_tag() {
    let mut b = encode_record(&all()[2]);
    b[0] = 3;
    assert_eq!(decode_record(&b), Err(DecodeError::WrongTag(3)));
}

#[test]
fn unknown_layout() {
    assert_eq!(LAYOUT, 2);
    for s in all() {
        for n in [0, 1, 3] {
            let mut b = encode_record(&s);
            b[1] = n;
            assert_eq!(decode_record(&b), Err(DecodeError::UnsupportedLayout(n)));
        }
    }
}

/// Offset of the listing pair in an encoded record: the 4-byte length and the 32-byte hash. The
/// marker hash is unique in `entry()`, so the search is exact.
fn listing_at(b: &[u8], cid_len: usize) -> usize {
    let hash = b.windows(32).position(|w| w == [0xEE; 32]).unwrap();
    hash - cid_len - 4
}

#[test]
fn old_layout_1_bytes_are_refused_cleanly() {
    // A layout 1 record is a layout 2 record without the listing pair, with layout bytes of 1.
    for s in all().into_iter().take(2) {
        let s = match s {
            State::Account(mut a) => {
                let e = a.canonical.as_mut().unwrap();
                (e.listing_cid, e.listing_sha256) = (String::new(), [0xEE; 32]);
                State::Account(a)
            }
            State::ThirdParty(mut e) => {
                (e.listing_cid, e.listing_sha256) = (String::new(), [0xEE; 32]);
                State::ThirdParty(e)
            }
            r => r,
        };
        let mut b = encode_record(&s);
        let at = listing_at(&b, 0);
        b.drain(at..at + 36);
        b[1] = 1;
        assert_eq!(decode_record(&b), Err(DecodeError::UnsupportedLayout(1)));
        // even with the layout byte forced to 2, the short body is malformed, not a panic
        b[1] = LAYOUT;
        assert!(matches!(decode_record(&b), Err(DecodeError::Malformed(_))));
    }
}

#[test]
fn non_utf8_listing_cid_is_malformed() {
    let mut e = entry(Kind::ThirdParty);
    (e.listing_cid, e.listing_sha256) = ("zA".into(), [0xEE; 32]);
    let mut b = encode_record(&State::ThirdParty(e));
    let at = listing_at(&b, 2);
    assert_eq!(&b[at..at + 6], &[2, 0, 0, 0, b'z', b'A']);
    b[at + 4] = 0xFF;
    assert!(matches!(decode_record(&b), Err(DecodeError::Malformed(_))));
}

/// Every text field at its limit (`limits.rs`), every option set.
fn max_entry() -> Entry {
    use registry_core::limits::*;
    let s = |n: usize| "x".repeat(n);
    Entry {
        name: s(NAME),
        version: s(VERSION),
        author_label: s(AUTHOR_LABEL),
        description: s(DESCRIPTION),
        tags: vec![s(TAG); TAGS],
        idl_cid: s(IDL_CID),
        listing_cid: s(LISTING_CID),
        source_url: s(SOURCE_URL),
        source_commit: s(SOURCE_COMMIT),
        source_cid: Some(s(SOURCE_CID)),
        build: BuildConfig {
            builder: s(BUILDER),
            manifest_path: s(MANIFEST_PATH),
            bin: s(BIN),
            features: s(FEATURES),
            locked: true,
        },
        prev_by_author: Some(id(9)),
        prev_third_party: Some(id(9)),
        ..entry(Kind::ThirdParty)
    }
}

#[test]
fn largest_entry_size() {
    let e = max_entry();
    let entry_len = borsh::to_vec(&e).unwrap().len();
    // ADR-29: 2,176 bytes at layout 1, plus 4 + 128 + 32 for the listing pair.
    assert_eq!(entry_len, 2_340);
    let tp = encode_record(&State::ThirdParty(e.clone()));
    assert_eq!(tp.len(), 2_341);
    let slot = encode_record(&State::Account(AccountRecord {
        layout: LAYOUT,
        canonical: Some(e.clone()),
        tp_head: Some(id(8)),
        tp_count: u32::MAX,
        author_head: Some(id(8)),
        author_count: u32::MAX,
    }));
    assert_eq!(slot.len(), 2_417);
    assert_eq!(decode_record(&tp), Ok(State::ThirdParty(e)));
}

#[test]
fn trailing_byte_refused() {
    for s in all() {
        let mut b = encode_record(&s);
        b.push(0);
        assert!(matches!(decode_record(&b), Err(DecodeError::Malformed(_))));
    }
}

#[test]
fn short_and_truncated() {
    assert_eq!(decode_record(&[]), Err(DecodeError::Empty));
    assert_eq!(decode_record(&[2]), Err(DecodeError::Empty));
    let b = encode_record(&all()[0]);
    assert!(matches!(
        decode_record(&b[..b.len() - 1]),
        Err(DecodeError::Malformed(_))
    ));
}
