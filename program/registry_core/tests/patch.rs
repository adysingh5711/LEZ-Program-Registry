use registry_core::limits::*;
use registry_core::*;

fn id(n: u8) -> AccountId {
    AccountId([n; 32])
}

fn entry() -> Entry {
    Entry {
        layout: LAYOUT,
        kind: Kind::Deployer,
        program: id(1),
        image_id: [2; 32],
        author: id(3),
        name: "counter".into(),
        version: "0.1.0".into(),
        author_label: "Ada".into(),
        description: "A counter.".into(),
        tags: vec!["demo".into()],
        idl_cid: "zDv".into(),
        idl_sha256: [4; 32],
        listing_cid: String::new(),
        listing_sha256: [0; 32],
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
        registered_at_ms: 10,
        updated_at_ms: 20,
        revision: 1,
        seq: 7,
        prev_global: Some(id(6)),
        prev_by_author: Some(id(8)),
        prev_third_party: None,
    }
}

#[test]
fn patch_empty_changes_nothing() {
    let mut e = entry();
    apply_patch(&mut e, Patch::default()).unwrap();
    assert_eq!(e, entry());
}

#[test]
fn patch_sets_only_given_fields() {
    let mut e = entry();
    let p = Patch {
        version: Some("0.2.0".into()),
        tags: Some(vec![]),
        image_id: Some([9; 32]),
        source_cid: Some("zSrc".into()),
        source_sha256: Some([7; 32]),
        ..Default::default()
    };
    apply_patch(&mut e, p).unwrap();
    let mut want = entry();
    want.version = "0.2.0".into();
    want.tags = vec![];
    want.image_id = [9; 32];
    want.source_cid = Some("zSrc".into());
    want.source_sha256 = Some([7; 32]);
    assert_eq!(e, want);
    // frozen fields untouched
    assert_eq!(
        (
            e.name.as_str(),
            e.kind,
            e.program,
            e.author,
            e.registered_at_ms,
            e.seq
        ),
        ("counter", Kind::Deployer, id(1), id(3), 10, 7)
    );
    assert_eq!(
        (e.prev_global, e.prev_by_author),
        (Some(id(6)), Some(id(8)))
    );
}

fn expect_edge(n: usize, mk: impl Fn(String) -> Patch) {
    let mut e = entry();
    assert_eq!(apply_patch(&mut e, mk("a".repeat(n))), Ok(()), "{n}");
    let before = e.clone();
    assert!(
        matches!(
            apply_patch(&mut e, mk("a".repeat(n + 1))),
            Err(LimitError::TooLong(_))
        ),
        "{}",
        n + 1
    );
    assert_eq!(e, before, "failed patch must not write");
}

#[test]
fn patch_limit_boundaries() {
    expect_edge(VERSION, |s| Patch {
        version: Some(s),
        ..Default::default()
    });
    expect_edge(DESCRIPTION, |s| Patch {
        description: Some(s),
        ..Default::default()
    });
    expect_edge(AUTHOR_LABEL, |s| Patch {
        author_label: Some(s),
        ..Default::default()
    });
    expect_edge(IDL_CID, |s| Patch {
        idl_cid: Some(s),
        ..Default::default()
    });
    expect_edge(SOURCE_URL, |s| Patch {
        source_url: Some(s),
        ..Default::default()
    });
    expect_edge(SOURCE_COMMIT, |s| Patch {
        source_commit: Some(s),
        ..Default::default()
    });
    expect_edge(SOURCE_CID, |s| Patch {
        source_cid: Some(s),
        ..Default::default()
    });
    expect_edge(BUILDER, |s| {
        let mut b = entry().build;
        b.builder = s;
        Patch {
            build: Some(b),
            ..Default::default()
        }
    });
    expect_edge(TAG, |s| Patch {
        tags: Some(vec![s]),
        ..Default::default()
    });
    expect_edge(LISTING_CID, |s| Patch {
        listing_cid: Some(s),
        ..Default::default()
    });
}

#[test]
fn patch_listing_set_leave_alone_clear() {
    let mut e = entry();
    let set = Patch {
        listing_cid: Some("zList".into()),
        listing_sha256: Some([7; 32]),
        ..Default::default()
    };
    apply_patch(&mut e, set).unwrap();
    assert_eq!(
        (e.listing_cid.as_str(), e.listing_sha256),
        ("zList", [7; 32])
    );
    // None leaves both alone
    apply_patch(
        &mut e,
        Patch {
            version: Some("0.3.0".into()),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        (e.listing_cid.as_str(), e.listing_sha256),
        ("zList", [7; 32])
    );
    // an empty CID clears the listing
    apply_patch(
        &mut e,
        Patch {
            listing_cid: Some(String::new()),
            listing_sha256: Some([0; 32]),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!((e.listing_cid.as_str(), e.listing_sha256), ("", [0; 32]));
    let mut want = entry();
    want.version = "0.3.0".into();
    assert_eq!(e, want);
    // too long: nothing is written, the error names the field
    let before = e.clone();
    assert_eq!(
        apply_patch(
            &mut e,
            Patch {
                listing_cid: Some("a".repeat(LISTING_CID + 1)),
                listing_sha256: Some([1; 32]),
                ..Default::default()
            }
        ),
        Err(LimitError::TooLong("listing_cid"))
    );
    assert_eq!(e, before);
}

#[test]
fn patch_tag_count_and_required() {
    let mut e = entry();
    assert_eq!(
        apply_patch(
            &mut e,
            Patch {
                tags: Some(vec!["t".into(); TAGS]),
                ..Default::default()
            }
        ),
        Ok(())
    );
    assert_eq!(
        apply_patch(
            &mut e,
            Patch {
                tags: Some(vec!["t".into(); TAGS + 1]),
                ..Default::default()
            }
        ),
        Err(LimitError::TooLong("tags"))
    );
    assert_eq!(
        apply_patch(
            &mut e,
            Patch {
                version: Some(String::new()),
                ..Default::default()
            }
        ),
        Err(LimitError::Empty("version"))
    );
    assert_eq!(
        apply_patch(
            &mut e,
            Patch {
                description: Some(String::new()),
                ..Default::default()
            }
        ),
        Err(LimitError::Empty("description"))
    );
}

#[test]
fn patch_borsh_roundtrip_and_msg_order() {
    use borsh::BorshDeserialize;
    let p = Patch {
        version: Some("1".into()),
        ..Default::default()
    };
    let m = Msg::Update {
        kind: Kind::Deployer,
        program: id(1),
        patch: p,
        now_ms: 5,
    };
    let b = borsh::to_vec(&m).unwrap();
    assert_eq!(b[0], 1, "Update is variant 1 (append-only)");
    assert_eq!(Msg::try_from_slice(&b).unwrap(), m);
    let i = Internal::Apply {
        patch: Patch::default(),
        now_ms: 1,
    };
    assert_eq!(borsh::to_vec(&i).unwrap()[0], 3, "Apply is variant 3");
}
