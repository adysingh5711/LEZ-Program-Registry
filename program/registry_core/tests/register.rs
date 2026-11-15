mod hops;
use hops::*;
use registry_core::*;

fn fields(name: &str) -> EntryFields {
    EntryFields {
        name: name.into(),
        version: "0.1.0".into(),
        author_label: "Ada".into(),
        description: "A counter.".into(),
        tags: vec!["demo".into()],
        idl_cid: "zDv".into(),
        idl_sha256: [4; 32],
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

fn register(program: AccountId, name: &str) -> Input {
    Input::Public(Msg::Register {
        kind: Kind::Deployer,
        program,
        fields: fields(name),
        now_ms: 1_000,
    })
}

const A: u8 = 0xA1;
const P: u8 = 0xB2;

#[test]
fn happy_path() {
    let mut c = Chain::new(&[id(A), id(P)]);
    let out = c.send(id(A), register(id(P), "counter")).unwrap();
    assert_eq!(out.hops, 3);
    // window is set by the first hop only
    assert_eq!(out.window, Some((1_000, 1_000 + WINDOW_MS)));

    let slot = c.account(id(P)).unwrap();
    let e = slot.canonical.unwrap();
    assert_eq!(
        (e.kind, e.program, e.author),
        (Kind::Deployer, id(P), id(A))
    );
    assert_eq!((e.seq, e.prev_global, e.prev_by_author), (0, None, None));
    assert_eq!(
        (e.registered_at_ms, e.updated_at_ms, e.revision),
        (1_000, 1_000, 0)
    );
    assert_eq!(e.image_id, [2; 32]);
    assert_eq!(c.account(id(A)).unwrap().author_head, Some(id(P)));
    assert_eq!(c.account(id(A)).unwrap().author_count, 1);
    let root = c.root().unwrap();
    assert_eq!((root.head, root.count), (Some(id(P)), 1));

    // a second program by the same author chains both lists
    c.signers.insert(id(0xC3));
    c.send(id(A), register(id(0xC3), "other")).unwrap();
    let e2 = c.account(id(0xC3)).unwrap().canonical.unwrap();
    assert_eq!(
        (e2.seq, e2.prev_global, e2.prev_by_author),
        (1, Some(id(P)), Some(id(P)))
    );
    assert_eq!(c.account(id(A)).unwrap().author_count, 2);
}

#[test]
fn register_copies_the_listing() {
    let mut c = Chain::new(&[id(A), id(P)]);
    let mut f = fields("counter");
    (f.listing_cid, f.listing_sha256) = ("zList".into(), [7; 32]);
    let msg = Input::Public(Msg::Register {
        kind: Kind::Deployer,
        program: id(P),
        fields: f,
        now_ms: 1_000,
    });
    c.send(id(A), msg).unwrap();
    let e = c.account(id(P)).unwrap().canonical.unwrap();
    assert_eq!(
        (e.listing_cid.as_str(), e.listing_sha256),
        ("zList", [7; 32])
    );
}

#[test]
fn over_long_listing_cid_is_field_too_long() {
    let mut c = Chain::new(&[id(A), id(P)]);
    let mut f = fields("counter");
    f.listing_cid = "a".repeat(registry_core::limits::LISTING_CID + 1);
    let msg = Input::Public(Msg::Register {
        kind: Kind::Deployer,
        program: id(P),
        fields: f,
        now_ms: 1_000,
    });
    assert_eq!(
        c.send(id(A), msg).err(),
        Some(RegError::FieldTooLong("listing_cid"))
    );
    assert!(c.account(id(P)).is_none());
}

#[test]
fn deployer_not_signed_is_unauthorized() {
    let mut c = Chain::new(&[id(A)]);
    assert_eq!(
        c.send(id(A), register(id(P), "counter")).err(),
        Some(RegError::Unauthorized)
    );
    // nothing changed, not even the author hop or Root
    assert!(c.state.is_empty());
}

#[test]
fn author_not_signed_is_unauthorized() {
    let mut c = Chain::new(&[id(P)]);
    assert_eq!(
        c.send(id(A), register(id(P), "counter")).err(),
        Some(RegError::Unauthorized)
    );
}

#[test]
fn second_deployer_entry_is_slot_taken() {
    let mut c = Chain::new(&[id(A), id(P), id(0xA2)]);
    c.send(id(A), register(id(P), "counter")).unwrap();
    assert_eq!(
        c.send(id(0xA2), register(id(P), "counter2")).err(),
        Some(RegError::SlotTaken)
    );
    assert_eq!(c.root().unwrap().count, 1, "failed register rolled back");
}

#[test]
fn root_call_with_internal_is_forged() {
    let c = Chain::new(&[id(A), id(P)]);
    let entry = match c
        .hop(id(A), None, register(id(P), "x"))
        .unwrap()
        .forward
        .unwrap()
        .1
    {
        Internal::Append { entry } => entry,
        _ => unreachable!(),
    };
    for (at, m) in [
        (
            root_addr(&c.program),
            Internal::Append {
                entry: entry.clone(),
            },
        ),
        (
            id(P),
            Internal::Place {
                entry: entry.clone(),
            },
        ),
    ] {
        assert_eq!(
            c.hop(at, None, Input::Internal(m)).err(),
            Some(RegError::ForgedInternal)
        );
    }
}

#[test]
fn internal_from_wrong_actor_is_forged() {
    let c = Chain::new(&[id(A), id(P)]);
    let Internal::Append { entry } = c
        .hop(id(A), None, register(id(P), "x"))
        .unwrap()
        .forward
        .unwrap()
        .1
    else {
        unreachable!()
    };
    // Place must come from Root, Append from the entry's author
    let m = Input::Internal(Internal::Place {
        entry: entry.clone(),
    });
    assert_eq!(
        c.hop(id(P), Some(id(A)), m).err(),
        Some(RegError::ForgedInternal)
    );
    let m = Input::Internal(Internal::Append { entry });
    assert_eq!(
        c.hop(root_addr(&c.program), Some(id(0x99)), m).err(),
        Some(RegError::ForgedInternal)
    );
}

#[test]
fn over_long_name_is_field_too_long() {
    let mut c = Chain::new(&[id(A), id(P)]);
    assert_eq!(
        c.send(id(A), register(id(P), &"a".repeat(65))).err(),
        Some(RegError::FieldTooLong("name"))
    );
    assert!(c.send(id(A), register(id(P), &"a".repeat(64))).is_ok());
}

#[test]
fn bad_name_and_empty_fields() {
    let mut c = Chain::new(&[id(A), id(P)]);
    assert_eq!(
        c.send(id(A), register(id(P), " lead")).err(),
        Some(RegError::BadName)
    );
    assert_eq!(
        c.send(id(A), register(id(P), "")).err(),
        Some(RegError::BadName)
    );
}

#[test]
fn register_sent_by_another_program_is_nested_call() {
    let c = Chain::new(&[id(A), id(P)]);
    // from = Some(actor of another program): even with A's signature it is refused
    assert_eq!(
        c.hop(id(A), Some(id(0x77)), register(id(P), "counter"))
            .err(),
        Some(RegError::NestedCall)
    );
}
