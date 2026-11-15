//! One named test per `Err` return in `src/handler.rs`, plus tag confusion, forged internals for
//! each `Internal` variant and public messages sent by another program (ADR-16).
//! Tests are named `branch_<handler>_<error>`, so `grep -c '^fn branch_' tests/branches.rs` counts them.
mod hops;
use borsh::BorshDeserialize;
use hops::*;
use registry_core::*;

const A: u8 = 0xA1;
const P: u8 = 0xB2;

fn fields() -> EntryFields {
    EntryFields {
        name: "counter".into(),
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

fn reg(kind: Kind, f: EntryFields) -> Input {
    Input::Public(Msg::Register {
        kind,
        program: id(P),
        fields: f,
        now_ms: 1_000,
    })
}

fn bump() -> Patch {
    Patch {
        version: Some("0.2.0".into()),
        ..Patch::default()
    }
}

fn upd(patch: Patch) -> Input {
    Input::Public(Msg::Update {
        kind: Kind::Deployer,
        program: id(P),
        patch,
        now_ms: 2_000,
    })
}

/// The entry that hop 1 hands to Root.
fn entry(c: &Chain, kind: Kind) -> Entry {
    match c
        .hop(id(A), None, reg(kind, fields()))
        .unwrap()
        .forward
        .unwrap()
        .1
    {
        Internal::Append { entry } => entry,
        _ => unreachable!(),
    }
}

fn root(c: &Chain) -> AccountId {
    root_addr(&c.program)
}

fn tp(c: &Chain) -> AccountId {
    entry_addr(&c.program, Kind::ThirdParty, &id(P), &id(A))
}

/// Run one hop with full control of the context.
fn run(
    c: &Chain,
    receiver: AccountId,
    from: Option<AccountId>,
    own: bool,
    auth: bool,
    pre: &[u8],
    input: Input,
) -> Result<Effects, RegError> {
    let ctx = Ctx {
        receiver,
        from,
        from_own_program: own,
        is_authorized: auth,
        pre_state: pre,
        self_program: c.program,
    };
    handle(&ctx, input)
}

fn account(canonical: Option<Entry>) -> Vec<u8> {
    encode_record(&State::Account(AccountRecord {
        layout: LAYOUT,
        canonical,
        tp_head: None,
        tp_count: 0,
        author_head: None,
        author_count: 0,
    }))
}

fn root_blob() -> Vec<u8> {
    encode_record(&State::Root(Root {
        layout: LAYOUT,
        head: None,
        count: 0,
    }))
}

fn tp_blob(c: &Chain) -> Vec<u8> {
    encode_record(&State::ThirdParty(entry(c, Kind::ThirdParty)))
}

fn is_bad_state(r: Result<Effects, RegError>) -> bool {
    matches!(r, Err(RegError::BadState(_)))
}

// ---- handle ----

#[test]
fn branch_handle_nested_call_for_register_and_update() {
    let c = Chain::new(&[id(A)]);
    for own in [false, true] {
        for m in [reg(Kind::Deployer, fields()), upd(bump())] {
            let r = run(&c, id(A), Some(id(0x77)), own, true, &[], m);
            assert_eq!(r.err(), Some(RegError::NestedCall));
        }
    }
}

#[test]
fn branch_handle_forged_internal_from_root_for_every_variant() {
    let c = Chain::new(&[id(A), id(P)]);
    let e = entry(&c, Kind::Deployer);
    let all = || {
        [
            Internal::Append { entry: e.clone() },
            Internal::Place { entry: e.clone() },
            Internal::Store { entry: e.clone() },
            Internal::Apply {
                patch: bump(),
                now_ms: 1,
            },
        ]
    };
    for own in [false, true] {
        for m in all() {
            let r = run(&c, id(P), None, own, true, &[], Input::Internal(m));
            assert_eq!(r.err(), Some(RegError::ForgedInternal));
        }
    }
}

#[test]
fn branch_handle_forged_internal_from_a_foreign_program_for_every_variant() {
    let c = Chain::new(&[id(A), id(P)]);
    let e = entry(&c, Kind::Deployer);
    for m in [
        Internal::Append { entry: e.clone() },
        Internal::Place { entry: e.clone() },
        Internal::Store { entry: e.clone() },
        Internal::Apply {
            patch: bump(),
            now_ms: 1,
        },
    ] {
        let r = run(
            &c,
            root(&c),
            Some(id(A)),
            false,
            true,
            &[],
            Input::Internal(m),
        );
        assert_eq!(r.err(), Some(RegError::ForgedInternal));
    }
}

// ---- read_account, read_root ----

#[test]
fn branch_read_account_wrong_tag_is_bad_state() {
    let c = Chain::new(&[id(A)]);
    // a Root blob and a third-party Entry blob at the author actor
    assert!(is_bad_state(run(
        &c,
        id(A),
        None,
        false,
        true,
        &root_blob(),
        reg(Kind::ThirdParty, fields())
    )));
    assert!(is_bad_state(run(
        &c,
        id(A),
        None,
        false,
        true,
        &tp_blob(&c),
        reg(Kind::ThirdParty, fields())
    )));
}

#[test]
fn branch_read_account_garbage_is_bad_state() {
    let c = Chain::new(&[id(A)]);
    assert!(is_bad_state(run(
        &c,
        id(A),
        None,
        false,
        true,
        &[0xFF, 0xFF, 0xFF],
        reg(Kind::ThirdParty, fields())
    )));
}

#[test]
fn branch_read_root_wrong_tag_is_bad_state() {
    let c = Chain::new(&[id(A)]);
    let e = entry(&c, Kind::Deployer);
    let m = || Input::Internal(Internal::Append { entry: e.clone() });
    assert!(is_bad_state(run(
        &c,
        root(&c),
        Some(id(A)),
        true,
        false,
        &account(None),
        m()
    )));
    assert!(is_bad_state(run(
        &c,
        root(&c),
        Some(id(A)),
        true,
        false,
        &[1, 1, 0],
        m()
    )));
}

// ---- register ----

#[test]
fn branch_register_unauthorized() {
    let c = Chain::new(&[id(A)]);
    assert_eq!(
        run(
            &c,
            id(A),
            None,
            false,
            false,
            &[],
            reg(Kind::Deployer, fields())
        )
        .err(),
        Some(RegError::Unauthorized)
    );
}

#[test]
fn branch_register_name_too_long() {
    let c = Chain::new(&[id(A)]);
    let f = EntryFields {
        name: "a".repeat(65),
        ..fields()
    };
    assert_eq!(
        run(&c, id(A), None, false, true, &[], reg(Kind::Deployer, f)).err(),
        Some(RegError::FieldTooLong("name"))
    );
}

#[test]
fn branch_register_bad_name() {
    let c = Chain::new(&[id(A)]);
    let f = EntryFields {
        name: " x".into(),
        ..fields()
    };
    assert_eq!(
        run(&c, id(A), None, false, true, &[], reg(Kind::Deployer, f)).err(),
        Some(RegError::BadName)
    );
}

#[test]
fn branch_register_empty_field() {
    let c = Chain::new(&[id(A)]);
    let f = EntryFields {
        version: String::new(),
        ..fields()
    };
    assert_eq!(
        run(&c, id(A), None, false, true, &[], reg(Kind::Deployer, f)).err(),
        Some(RegError::FieldEmpty("version"))
    );
}

#[test]
fn branch_register_field_too_long() {
    let c = Chain::new(&[id(A)]);
    let f = EntryFields {
        description: "d".repeat(513),
        ..fields()
    };
    assert_eq!(
        run(&c, id(A), None, false, true, &[], reg(Kind::Deployer, f)).err(),
        Some(RegError::FieldTooLong("description"))
    );
}

// ---- append ----

#[test]
fn branch_append_bad_target() {
    let c = Chain::new(&[id(A)]);
    let m = Input::Internal(Internal::Append {
        entry: entry(&c, Kind::Deployer),
    });
    assert_eq!(
        run(&c, id(0x55), Some(id(A)), true, false, &[], m).err(),
        Some(RegError::BadTarget)
    );
}

#[test]
fn branch_append_sender_is_not_the_author() {
    let c = Chain::new(&[id(A)]);
    let m = Input::Internal(Internal::Append {
        entry: entry(&c, Kind::Deployer),
    });
    assert_eq!(
        run(&c, root(&c), Some(id(0x99)), true, false, &[], m).err(),
        Some(RegError::ForgedInternal)
    );
}

// ---- place ----

#[test]
fn branch_place_bad_target() {
    let c = Chain::new(&[id(A)]);
    let m = Input::Internal(Internal::Place {
        entry: entry(&c, Kind::Deployer),
    });
    assert_eq!(
        run(&c, id(0x55), Some(root(&c)), true, true, &[], m).err(),
        Some(RegError::BadTarget)
    );
}

#[test]
fn branch_place_sender_is_not_root() {
    let c = Chain::new(&[id(A)]);
    let m = Input::Internal(Internal::Place {
        entry: entry(&c, Kind::Deployer),
    });
    assert_eq!(
        run(&c, id(P), Some(id(A)), true, true, &[], m).err(),
        Some(RegError::ForgedInternal)
    );
}

#[test]
fn branch_place_deployer_unauthorized() {
    let c = Chain::new(&[id(A)]);
    let m = Input::Internal(Internal::Place {
        entry: entry(&c, Kind::Deployer),
    });
    assert_eq!(
        run(&c, id(P), Some(root(&c)), true, false, &[], m).err(),
        Some(RegError::Unauthorized)
    );
}

#[test]
fn branch_place_deployer_slot_taken() {
    let c = Chain::new(&[id(A)]);
    let e = entry(&c, Kind::Deployer);
    let m = Input::Internal(Internal::Place { entry: e.clone() });
    assert_eq!(
        run(&c, id(P), Some(root(&c)), true, true, &account(Some(e)), m).err(),
        Some(RegError::SlotTaken)
    );
}

#[test]
fn branch_place_bad_state() {
    let c = Chain::new(&[id(A)]);
    let m = |k| {
        Input::Internal(Internal::Place {
            entry: entry(&c, k),
        })
    };
    assert!(is_bad_state(run(
        &c,
        id(P),
        Some(root(&c)),
        true,
        true,
        &root_blob(),
        m(Kind::Deployer)
    )));
    assert!(is_bad_state(run(
        &c,
        id(P),
        Some(root(&c)),
        true,
        false,
        &root_blob(),
        m(Kind::ThirdParty)
    )));
}

// ---- store ----

#[test]
fn branch_store_bad_target_wrong_receiver() {
    let c = Chain::new(&[id(A)]);
    let m = Input::Internal(Internal::Store {
        entry: entry(&c, Kind::ThirdParty),
    });
    assert_eq!(
        run(&c, id(0x55), Some(id(P)), true, false, &[], m).err(),
        Some(RegError::BadTarget)
    );
}

#[test]
fn branch_store_bad_target_deployer_entry() {
    let c = Chain::new(&[id(A)]);
    let m = Input::Internal(Internal::Store {
        entry: entry(&c, Kind::Deployer),
    });
    assert_eq!(
        run(&c, id(P), Some(id(P)), true, false, &[], m).err(),
        Some(RegError::BadTarget)
    );
}

#[test]
fn branch_store_sender_is_not_the_slot() {
    let c = Chain::new(&[id(A)]);
    let m = Input::Internal(Internal::Store {
        entry: entry(&c, Kind::ThirdParty),
    });
    assert_eq!(
        run(&c, tp(&c), Some(id(A)), true, false, &[], m).err(),
        Some(RegError::ForgedInternal)
    );
}

#[test]
fn branch_store_slot_taken() {
    let c = Chain::new(&[id(A)]);
    let m = Input::Internal(Internal::Store {
        entry: entry(&c, Kind::ThirdParty),
    });
    assert_eq!(
        run(&c, tp(&c), Some(id(P)), true, false, &tp_blob(&c), m).err(),
        Some(RegError::SlotTaken)
    );
}

// ---- update ----

#[test]
fn branch_update_unauthorized() {
    let c = Chain::new(&[id(A)]);
    assert_eq!(
        run(&c, id(A), None, false, false, &[], upd(bump())).err(),
        Some(RegError::Unauthorized)
    );
}

#[test]
fn branch_update_bad_patch() {
    let c = Chain::new(&[id(A)]);
    let long = Patch {
        version: Some("v".repeat(33)),
        ..Patch::default()
    };
    assert_eq!(
        run(&c, id(A), None, false, true, &[], upd(long)).err(),
        Some(RegError::FieldTooLong("version"))
    );
    let empty = Patch {
        description: Some(String::new()),
        ..Patch::default()
    };
    assert_eq!(
        run(&c, id(A), None, false, true, &[], upd(empty)).err(),
        Some(RegError::FieldEmpty("description"))
    );
}

// ---- apply ----

fn apply_input(patch: Patch) -> Input {
    Input::Internal(Internal::Apply {
        patch,
        now_ms: 2_000,
    })
}

#[test]
fn branch_apply_not_found_on_an_empty_account() {
    let c = Chain::new(&[id(A)]);
    assert_eq!(
        run(
            &c,
            id(P),
            Some(id(A)),
            true,
            false,
            &[],
            apply_input(bump())
        )
        .err(),
        Some(RegError::NotFound)
    );
}

#[test]
fn branch_apply_not_found_without_a_deployer_entry() {
    let c = Chain::new(&[id(A)]);
    assert_eq!(
        run(
            &c,
            id(P),
            Some(id(A)),
            true,
            false,
            &account(None),
            apply_input(bump())
        )
        .err(),
        Some(RegError::NotFound)
    );
}

#[test]
fn branch_apply_bad_target_root_record() {
    let c = Chain::new(&[id(A)]);
    assert_eq!(
        run(
            &c,
            root(&c),
            Some(id(A)),
            true,
            false,
            &root_blob(),
            apply_input(bump())
        )
        .err(),
        Some(RegError::BadTarget)
    );
}

#[test]
fn branch_apply_bad_target_wrong_receiver() {
    let c = Chain::new(&[id(A)]);
    let pre = account(Some(entry(&c, Kind::Deployer)));
    assert_eq!(
        run(
            &c,
            id(0x66),
            Some(id(A)),
            true,
            false,
            &pre,
            apply_input(bump())
        )
        .err(),
        Some(RegError::BadTarget)
    );
}

#[test]
fn branch_apply_not_author() {
    let c = Chain::new(&[id(A)]);
    let pre = account(Some(entry(&c, Kind::Deployer)));
    assert_eq!(
        run(
            &c,
            id(P),
            Some(id(0x99)),
            true,
            false,
            &pre,
            apply_input(bump())
        )
        .err(),
        Some(RegError::NotAuthor)
    );
    let pre = tp_blob(&c);
    assert_eq!(
        run(
            &c,
            tp(&c),
            Some(id(0x99)),
            true,
            false,
            &pre,
            apply_input(bump())
        )
        .err(),
        Some(RegError::NotAuthor)
    );
}

#[test]
fn branch_apply_bad_patch_even_when_forwarded_unchecked() {
    let c = Chain::new(&[id(A)]);
    let pre = account(Some(entry(&c, Kind::Deployer)));
    let bad = Patch {
        description: Some("x".repeat(513)),
        ..Patch::default()
    };
    assert_eq!(
        run(&c, id(P), Some(id(A)), true, false, &pre, apply_input(bad)).err(),
        Some(RegError::FieldTooLong("description"))
    );
}

#[test]
fn branch_apply_bad_state() {
    let c = Chain::new(&[id(A)]);
    assert!(is_bad_state(run(
        &c,
        id(P),
        Some(id(A)),
        true,
        false,
        &[7, 7, 7],
        apply_input(bump())
    )));
}

// ---- tag confusion ----

#[test]
fn tag_confusion_entry_blob_is_not_an_account_record() {
    let c = Chain::new(&[id(A)]);
    let e = entry(&c, Kind::ThirdParty);
    // tagged blob: decodes as the ThirdParty variant, never as an account
    assert!(matches!(
        decode_record(&tp_blob(&c)),
        Ok(State::ThirdParty(_))
    ));
    // bare entry bytes (no tag) do not parse as an AccountRecord
    assert!(AccountRecord::try_from_slice(&borsh::to_vec(&e).unwrap()).is_err());
}

#[test]
fn tag_confusion_every_record_kind_is_refused_where_another_is_expected() {
    let c = Chain::new(&[id(A)]);
    let e = entry(&c, Kind::Deployer);
    // account as Root, Root as account, Entry as Root
    let m = |e: &Entry| Input::Internal(Internal::Append { entry: e.clone() });
    assert!(is_bad_state(run(
        &c,
        root(&c),
        Some(id(A)),
        true,
        false,
        &tp_blob(&c),
        m(&e)
    )));
    assert!(is_bad_state(run(
        &c,
        id(A),
        None,
        false,
        true,
        &root_blob(),
        reg(Kind::Deployer, fields())
    )));
}
