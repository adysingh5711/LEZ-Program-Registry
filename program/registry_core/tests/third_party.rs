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

fn reg(kind: Kind, program: AccountId, name: &str) -> Input {
    Input::Public(Msg::Register {
        kind,
        program,
        fields: fields(name),
        now_ms: 1_000,
    })
}

fn tp_addr(c: &Chain, p: AccountId, a: AccountId) -> AccountId {
    entry_addr(&c.program, Kind::ThirdParty, &p, &a)
}

fn entry_at(c: &Chain, at: AccountId) -> Entry {
    match decode_record(&c.state[&at]).unwrap() {
        State::ThirdParty(e) => e,
        State::Account(a) => a.canonical.expect("no deployer entry"),
        _ => panic!("not an entry"),
    }
}

/// Follow `next` from `head` and collect names.
fn walk(
    c: &Chain,
    mut at: Option<AccountId>,
    next: fn(&Entry) -> Option<AccountId>,
) -> Vec<String> {
    let mut out = vec![];
    while let Some(a) = at {
        let e = entry_at(c, a);
        out.push(e.name.clone());
        at = next(&e);
    }
    out
}

const A: u8 = 0xA1;
const B: u8 = 0xA2;
const P: u8 = 0xB2;
const Q: u8 = 0xB3;

#[test]
fn third_party_needs_no_signature_on_program() {
    let mut c = Chain::new(&[id(A)]); // P does not sign
    let out = c.send(id(A), reg(Kind::ThirdParty, id(P), "tp")).unwrap();
    assert_eq!(out.hops, 4);
    assert_eq!(out.window, Some((1_000, 1_000 + WINDOW_MS)));
    let e = entry_at(&c, tp_addr(&c, id(P), id(A)));
    assert_eq!(
        (e.kind, e.program, e.author, e.seq),
        (Kind::ThirdParty, id(P), id(A), 0)
    );
    let slot = c.account(id(P)).unwrap();
    assert!(slot.canonical.is_none());
    assert_eq!(
        (slot.tp_head, slot.tp_count),
        (Some(tp_addr(&c, id(P), id(A))), 1)
    );
}

#[test]
fn third_party_author_must_sign() {
    let mut c = Chain::new(&[]);
    assert_eq!(
        c.send(id(A), reg(Kind::ThirdParty, id(P), "tp")).err(),
        Some(RegError::Unauthorized)
    );
    assert!(c.state.is_empty());
}

#[test]
fn same_author_twice_on_one_program_is_slot_taken() {
    let mut c = Chain::new(&[id(A)]);
    c.send(id(A), reg(Kind::ThirdParty, id(P), "one")).unwrap();
    assert_eq!(
        c.send(id(A), reg(Kind::ThirdParty, id(P), "two")).err(),
        Some(RegError::SlotTaken)
    );
    // rolled back whole: counters unchanged
    assert_eq!(c.account(id(P)).unwrap().tp_count, 1);
    assert_eq!(c.account(id(A)).unwrap().author_count, 1);
    assert_eq!(c.root().unwrap().count, 1);
    // same author, another program is fine
    c.send(id(A), reg(Kind::ThirdParty, id(Q), "three"))
        .unwrap();
}

#[test]
fn pointers_chain_across_mixed_kinds() {
    let mut c = Chain::new(&[id(A), id(B), id(P)]);
    c.send(id(A), reg(Kind::ThirdParty, id(P), "a-tp-p"))
        .unwrap(); // seq 0
    c.send(id(B), reg(Kind::ThirdParty, id(P), "b-tp-p"))
        .unwrap(); // seq 1
    c.send(id(A), reg(Kind::Deployer, id(P), "a-dep-p"))
        .unwrap(); // seq 2
    c.send(id(A), reg(Kind::ThirdParty, id(Q), "a-tp-q"))
        .unwrap(); // seq 3
    c.send(id(B), reg(Kind::ThirdParty, id(Q), "b-tp-q"))
        .unwrap(); // seq 4

    let root = c.root().unwrap();
    assert_eq!(root.count, 5);
    assert_eq!(
        walk(&c, root.head, |e| e.prev_global),
        ["b-tp-q", "a-tp-q", "a-dep-p", "b-tp-p", "a-tp-p"]
    );

    let a = c.account(id(A)).unwrap();
    assert_eq!(a.author_count, 3);
    assert_eq!(
        walk(&c, a.author_head, |e| e.prev_by_author),
        ["a-tp-q", "a-dep-p", "a-tp-p"]
    );
    let b = c.account(id(B)).unwrap();
    assert_eq!(b.author_count, 2);
    assert_eq!(
        walk(&c, b.author_head, |e| e.prev_by_author),
        ["b-tp-q", "b-tp-p"]
    );

    // per-program third-party list skips the deployer entry
    let p = c.account(id(P)).unwrap();
    assert_eq!(p.tp_count, 2);
    assert_eq!(
        walk(&c, p.tp_head, |e| e.prev_third_party),
        ["b-tp-p", "a-tp-p"]
    );
    assert_eq!(p.canonical.unwrap().name, "a-dep-p");
    let q = c.account(id(Q)).unwrap();
    assert_eq!(q.tp_count, 2);
    assert_eq!(
        walk(&c, q.tp_head, |e| e.prev_third_party),
        ["b-tp-q", "a-tp-q"]
    );
}

#[test]
fn store_is_only_accepted_from_the_slot() {
    let c = Chain::new(&[id(A)]);
    let Internal::Append { entry } = c
        .hop(id(A), None, reg(Kind::ThirdParty, id(P), "x"))
        .unwrap()
        .forward
        .unwrap()
        .1
    else {
        unreachable!()
    };
    let at = tp_addr(&c, id(P), id(A));
    let st = |from| {
        c.hop(
            at,
            from,
            Input::Internal(Internal::Store {
                entry: entry.clone(),
            }),
        )
    };
    assert_eq!(st(None).err(), Some(RegError::ForgedInternal));
    assert_eq!(st(Some(id(A))).err(), Some(RegError::ForgedInternal));
    assert!(st(Some(id(P))).is_ok());
    // wrong target PDA
    let m = Input::Internal(Internal::Store { entry });
    assert_eq!(
        c.hop(id(0x55), Some(id(P)), m).err(),
        Some(RegError::BadTarget)
    );
}
