//! Each flow of the registry, run on the built ELF in the LEZ host executor (no sequencer).
//! Needs `artifacts/registry.bin` (scripts/build-guest.sh).

use registry_core::{
    AccountId as Id, BuildConfig, EntryFields, Kind, Msg, Patch, State,
    handler::{entry_addr, root_addr},
};
use registry_program_tests::{Runner, rid};

const A: Id = Id([1; 32]); // author of the deployer entry
const P: Id = Id([2; 32]); // the program being registered
const C: Id = Id([3; 32]); // third party
const B: Id = Id([4; 32]); // bystander

fn fields(name: &str) -> EntryFields {
    EntryFields {
        name: name.into(),
        version: "0.1.0".into(),
        author_label: "Ada".into(),
        description: "A counter.".into(),
        tags: vec!["demo".into(), "counter".into()],
        idl_cid: "zDv".into(),
        idl_sha256: [4; 32],
        listing_cid: String::new(),
        listing_sha256: [0; 32],
        image_id: [2; 32],
        source_url: "https://example.org/ada".into(),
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
fn register(kind: Kind, program: Id) -> Msg {
    Msg::Register {
        kind,
        program,
        fields: fields("counter"),
        now_ms: 1_000,
    }
}
fn update(kind: Kind, program: Id) -> Msg {
    let patch = Patch {
        version: Some("0.2.0".into()),
        description: Some("Updated.".into()),
        ..Patch::default()
    };
    Msg::Update {
        kind,
        program,
        patch,
        now_ms: 2_000,
    }
}

fn runner() -> (Runner, Id, Id) {
    let r = Runner::from_artifact().expect("artifacts/registry.bin");
    let spk = rid(r.spk);
    (r, root_addr(&spk), spk)
}

fn account(r: &Runner, id: Id) -> registry_core::AccountRecord {
    match r.record(id) {
        Some(State::Account(a)) => a,
        other => panic!("expected an account record, got {other:?}"),
    }
}

/// Deployer entry of P by A: the most common first step of the flows below.
fn register_deployer(r: &mut Runner, root: Id) {
    let hops = r
        .tx(&register(Kind::Deployer, P), A, &[P], &[A, root, P])
        .unwrap();
    assert_eq!(hops.len(), 3);
}

#[test]
fn deployer_register_ok() {
    let (mut r, root, _) = runner();
    register_deployer(&mut r, root);
    let slot = account(&r, P);
    let e = slot.canonical.expect("slot holds the deployer entry");
    assert_eq!((e.kind, e.program, e.author), (Kind::Deployer, P, A));
    assert_eq!(
        (e.name.as_str(), e.version.as_str(), e.tags.len()),
        ("counter", "0.1.0", 2)
    );
    assert_eq!(
        (e.seq, e.revision, e.registered_at_ms, e.prev_global),
        (0, 0, 1_000, None)
    );
    let author = account(&r, A);
    assert_eq!((author.author_head, author.author_count), (Some(P), 1));
    match r.record(root) {
        Some(State::Root(rt)) => assert_eq!((rt.head, rt.count), (Some(P), 1)),
        other => panic!("expected root, got {other:?}"),
    }
}

#[test]
fn deployer_register_without_program_key_fails() {
    let (mut r, root, _) = runner();
    assert!(
        r.tx(&register(Kind::Deployer, P), A, &[], &[A, root, P])
            .is_err()
    );
    assert!(
        r.record(A).is_none() && r.record(root).is_none() && r.record(P).is_none(),
        "nothing written"
    );
}

#[test]
fn third_party_register_ok() {
    let (mut r, root, spk) = runner();
    register_deployer(&mut r, root);
    let tp = entry_addr(&spk, Kind::ThirdParty, &P, &C);
    let hops = r
        .tx(&register(Kind::ThirdParty, P), C, &[], &[C, root, P, tp])
        .unwrap();
    assert_eq!(hops.len(), 4);
    let State::ThirdParty(e) = r.record(tp).expect("entry at its PDA") else {
        panic!("not a third-party record")
    };
    assert_eq!((e.kind, e.program, e.author), (Kind::ThirdParty, P, C));
    assert_eq!(
        (e.seq, e.prev_global, e.prev_by_author, e.prev_third_party),
        (1, Some(P), None, None)
    );
    let slot = account(&r, P);
    assert_eq!((slot.tp_head, slot.tp_count), (Some(tp), 1));
    assert!(slot.canonical.is_some(), "deployer entry untouched");
    assert_eq!(account(&r, C).author_head, Some(tp));
}

#[test]
fn update_by_author_ok() {
    let (mut r, root, _) = runner();
    register_deployer(&mut r, root);
    assert_eq!(
        r.tx(&update(Kind::Deployer, P), A, &[], &[A, P])
            .unwrap()
            .len(),
        2
    );
    let e = account(&r, P).canonical.unwrap();
    assert_eq!(
        (e.version.as_str(), e.description.as_str(), e.revision),
        ("0.2.0", "Updated.", 1)
    );
    assert_eq!(
        (e.registered_at_ms, e.updated_at_ms, e.name.as_str()),
        (1_000, 2_000, "counter")
    );
}

#[test]
fn update_by_other_account_fails() {
    let (mut r, root, _) = runner();
    register_deployer(&mut r, root);
    let before = account(&r, P);
    assert!(r.tx(&update(Kind::Deployer, P), B, &[], &[B, P]).is_err());
    assert_eq!(account(&r, P), before, "entry unchanged");
}

#[test]
fn second_deployer_entry_fails() {
    let (mut r, root, _) = runner();
    register_deployer(&mut r, root);
    let a2 = Id([5; 32]);
    assert!(
        r.tx(&register(Kind::Deployer, P), a2, &[P], &[a2, root, P])
            .is_err()
    );
    assert_eq!(
        account(&r, P).canonical.unwrap().author,
        A,
        "first entry kept"
    );
    assert!(r.record(a2).is_none());
    match r.record(root) {
        Some(State::Root(rt)) => assert_eq!(rt.count, 1, "failed register rolled back"),
        other => panic!("expected root, got {other:?}"),
    }
}
