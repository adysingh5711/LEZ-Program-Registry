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
    for s in all() {
        let mut b = encode_record(&s);
        b[1] = 2;
        assert_eq!(decode_record(&b), Err(DecodeError::UnsupportedLayout(2)));
    }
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
