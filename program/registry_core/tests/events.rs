//! The final hop of each flow emits one event; no other hop does. Selector = sha256("lez_registry::<Name>")[..8].
mod hops;
use hops::*;
use registry_core::events::{Registered, RegistryEvent, Updated, selector};
use registry_core::*;

fn fields() -> EntryFields {
    EntryFields {
        name: "ctr".into(),
        version: "0.1.0".into(),
        author_label: String::new(),
        description: "A counter.".into(),
        tags: vec![],
        idl_cid: "zDv".into(),
        idl_sha256: [4; 32],
        listing_cid: String::new(),
        listing_sha256: [0; 32],
        image_id: [2; 32],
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
    }
}

/// Events of each hop, in order.
fn events(c: &mut Chain, at: AccountId, input: Input) -> Vec<Option<Event>> {
    let (mut at, mut from, mut input, mut out) = (at, None, input, vec![]);
    loop {
        let fx = c.hop(at, from, input).unwrap();
        c.state.insert(at, fx.new_state);
        out.push(fx.event);
        let Some((to, m)) = fx.forward else {
            return out;
        };
        (from, at, input) = (Some(at), to, Input::Internal(m));
    }
}

fn register(kind: Kind, p: AccountId) -> Input {
    Input::Public(Msg::Register {
        kind,
        program: p,
        fields: fields(),
        now_ms: 1,
    })
}

fn update(kind: Kind, p: AccountId) -> Input {
    let patch = Patch {
        description: Some("new".into()),
        ..Default::default()
    };
    Input::Public(Msg::Update {
        kind,
        program: p,
        patch,
        now_ms: 2,
    })
}

#[test]
fn events_selector_is_namespaced_sha256_prefix() {
    // sha256("lez_registry::Registered") and ("lez_registry::Updated"), first 8 bytes, pinned.
    assert_eq!(hex::encode(selector("Registered")), "9320717d3e342760");
    assert_eq!(hex::encode(selector("Updated")), "cc3800f61c15dcdd");
    assert_ne!(selector("Registered"), selector("Updated"));
}

#[test]
fn events_deployer_register_emits_registered_on_the_slot_hop_only() {
    let (a, p) = (id(1), id(2));
    let mut c = Chain::new(&[a, p]);
    let ev = events(&mut c, a, register(Kind::Deployer, p));
    assert_eq!(ev.len(), 3); // author actor, root, slot
    assert!(ev[0].is_none() && ev[1].is_none());
    let want = Registered {
        program: p,
        author: a,
        kind: Kind::Deployer,
        seq: 0,
    }
    .to_event();
    assert_eq!(ev[2], Some(want));
}

#[test]
fn events_third_party_register_emits_registered_on_the_pda_hop_only() {
    let (a, p) = (id(1), id(2));
    let mut c = Chain::new(&[a]);
    let ev = events(&mut c, a, register(Kind::ThirdParty, p));
    assert_eq!(ev.len(), 4); // author actor, root, slot, pda
    assert!(ev[..3].iter().all(Option::is_none));
    assert_eq!(
        ev[3],
        Some(
            Registered {
                program: p,
                author: a,
                kind: Kind::ThirdParty,
                seq: 0
            }
            .to_event()
        )
    );
}

#[test]
fn events_update_emits_updated_with_the_new_revision_on_the_apply_hop_only() {
    let (a, p) = (id(1), id(2));
    let mut c = Chain::new(&[a, p]);
    events(&mut c, a, register(Kind::Deployer, p));
    let ev = events(&mut c, a, update(Kind::Deployer, p));
    assert_eq!(ev.len(), 2);
    assert!(ev[0].is_none());
    assert_eq!(
        ev[1],
        Some(
            Updated {
                program: p,
                author: a,
                kind: Kind::Deployer,
                revision: 1
            }
            .to_event()
        )
    );
}
