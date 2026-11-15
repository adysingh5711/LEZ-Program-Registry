mod hops;
use hops::*;
use registry_core::*;

fn fields(name: &str) -> EntryFields {
    EntryFields {
        name: name.into(),
        version: "0.1.0".into(),
        author_label: "Ada".into(),
        description: "A counter.".into(),
        tags: vec![],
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

fn reg(kind: Kind, program: AccountId) -> Input {
    Input::Public(Msg::Register {
        kind,
        program,
        fields: fields("ctr"),
        now_ms: 1_000,
    })
}

fn upd(kind: Kind, program: AccountId, patch: Patch, now_ms: u64) -> Input {
    Input::Public(Msg::Update {
        kind,
        program,
        patch,
        now_ms,
    })
}

fn entry_at(c: &Chain, at: AccountId) -> Entry {
    match decode_record(&c.state[&at]).unwrap() {
        State::ThirdParty(e) => e,
        State::Account(a) => a.canonical.expect("no deployer entry"),
        _ => panic!("not an entry"),
    }
}

fn bump() -> Patch {
    Patch {
        version: Some("0.2.0".into()),
        description: Some("Better.".into()),
        ..Patch::default()
    }
}

const A: u8 = 0xA1;
const B: u8 = 0xA2;
const P: u8 = 0xB2;

#[test]
fn author_updates_deployer_entry() {
    let mut c = Chain::new(&[id(A), id(P)]);
    c.send(id(A), reg(Kind::Deployer, id(P))).unwrap();
    let before = entry_at(&c, id(P));
    assert_eq!(before.revision, 0);

    let out = c
        .send(id(A), upd(Kind::Deployer, id(P), bump(), 5_000))
        .unwrap();
    assert_eq!(out.hops, 2);
    assert_eq!(out.window, Some((5_000, 5_000 + WINDOW_MS)));
    let e = entry_at(&c, id(P));
    assert_eq!(
        (e.version.as_str(), e.description.as_str()),
        ("0.2.0", "Better.")
    );
    assert_eq!(
        (e.revision, e.updated_at_ms, e.registered_at_ms),
        (1, 5_000, 1_000)
    );
    // untouched fields and list pointers stay
    assert_eq!(
        (e.name, e.seq, e.prev_global, e.image_id),
        (before.name, before.seq, before.prev_global, before.image_id)
    );

    c.send(id(A), upd(Kind::Deployer, id(P), bump(), 6_000))
        .unwrap();
    assert_eq!(entry_at(&c, id(P)).revision, 2);
}

#[test]
fn update_sets_and_clears_the_listing() {
    let mut c = Chain::new(&[id(A), id(P)]);
    c.send(id(A), reg(Kind::Deployer, id(P))).unwrap();
    let listing = |cid: &str, h: [u8; 32]| Patch {
        listing_cid: Some(cid.into()),
        listing_sha256: Some(h),
        ..Patch::default()
    };
    c.send(
        id(A),
        upd(Kind::Deployer, id(P), listing("zList", [7; 32]), 5_000),
    )
    .unwrap();
    let e = entry_at(&c, id(P));
    assert_eq!(
        (e.listing_cid.as_str(), e.listing_sha256),
        ("zList", [7; 32])
    );
    assert_eq!((e.revision, e.updated_at_ms), (1, 5_000));
    // a patch without the pair leaves it alone
    c.send(id(A), upd(Kind::Deployer, id(P), bump(), 6_000))
        .unwrap();
    assert_eq!(entry_at(&c, id(P)).listing_cid, "zList");
    c.send(
        id(A),
        upd(Kind::Deployer, id(P), listing("", [0; 32]), 7_000),
    )
    .unwrap();
    let e = entry_at(&c, id(P));
    assert_eq!(
        (e.listing_cid.as_str(), e.listing_sha256, e.revision),
        ("", [0; 32], 3)
    );
}

#[test]
fn author_updates_third_party_entry() {
    let mut c = Chain::new(&[id(A)]); // P does not sign
    c.send(id(A), reg(Kind::ThirdParty, id(P))).unwrap();
    let out = c
        .send(id(A), upd(Kind::ThirdParty, id(P), bump(), 7_000))
        .unwrap();
    assert_eq!(out.hops, 2);
    let e = entry_at(&c, entry_addr(&c.program, Kind::ThirdParty, &id(P), &id(A)));
    assert_eq!(
        (
            e.version.as_str(),
            e.revision,
            e.updated_at_ms,
            e.registered_at_ms
        ),
        ("0.2.0", 1, 7_000, 1_000)
    );
}

#[test]
fn other_signer_cannot_update() {
    let mut c = Chain::new(&[id(A), id(B), id(P)]);
    c.send(id(A), reg(Kind::Deployer, id(P))).unwrap();
    // B signs, so B's own hop passes, but the slot holds A's entry: B has no entry at all on P.
    let r = c.send(id(B), upd(Kind::ThirdParty, id(P), bump(), 5_000));
    assert_eq!(r.unwrap_err(), RegError::NotFound);
    // B aims at A's deployer slot: the hop reaches Apply from B and is refused.
    let r = c.send(id(B), upd(Kind::Deployer, id(P), bump(), 5_000));
    assert_eq!(r.unwrap_err(), RegError::NotAuthor);
    assert_eq!(entry_at(&c, id(P)).revision, 0);
}

#[test]
fn unsigned_update_is_refused() {
    let mut c = Chain::new(&[id(A), id(P)]);
    c.send(id(A), reg(Kind::Deployer, id(P))).unwrap();
    c.signers.remove(&id(A));
    let r = c.send(id(A), upd(Kind::Deployer, id(P), bump(), 5_000));
    assert_eq!(r.unwrap_err(), RegError::Unauthorized);
}

#[test]
fn update_from_another_program_is_nested_call() {
    let mut c = Chain::new(&[id(A), id(P)]);
    c.send(id(A), reg(Kind::Deployer, id(P))).unwrap();
    let r = c.hop(
        id(A),
        Some(id(0xCC)),
        upd(Kind::Deployer, id(P), bump(), 5_000),
    );
    assert_eq!(r.unwrap_err(), RegError::NestedCall);
}

#[test]
fn bad_patch_is_refused_at_the_author_hop_and_changes_nothing() {
    let mut c = Chain::new(&[id(A), id(P)]);
    c.send(id(A), reg(Kind::Deployer, id(P))).unwrap();
    let long = Patch {
        description: Some("x".repeat(513)),
        ..Patch::default()
    };
    let r = c.send(id(A), upd(Kind::Deployer, id(P), long, 5_000));
    assert_eq!(r.unwrap_err(), RegError::FieldTooLong("description"));
    assert_eq!(entry_at(&c, id(P)).revision, 0);
}

#[test]
fn apply_needs_an_existing_entry_and_a_registry_sender() {
    let mut c = Chain::new(&[id(A)]);
    // nothing registered: the slot is empty
    let r = c.send(id(A), upd(Kind::Deployer, id(P), bump(), 5_000));
    assert_eq!(r.unwrap_err(), RegError::NotFound);
    // Apply at the root of a transaction is a forged internal message
    let apply = Input::Internal(Internal::Apply {
        patch: bump(),
        now_ms: 1,
    });
    assert_eq!(
        c.hop(id(P), None, apply).unwrap_err(),
        RegError::ForgedInternal
    );
}
