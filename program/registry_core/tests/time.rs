//! Timestamps come from the chain's validity window (ADR-05): only the first hop sets it, no clock read.
mod hops;
use hops::*;
use registry_core::*;

const NOW: u64 = 1_700_000_000_000;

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

/// Window of each hop, in order, for a root call (no commit between hops beyond the runner's own).
fn windows(c: &mut Chain, at: AccountId, input: Input) -> Vec<Option<(u64, u64)>> {
    let (mut at, mut from, mut input, mut out) = (at, None, input, vec![]);
    loop {
        let fx = c.hop(at, from, input).unwrap();
        c.state.insert(at, fx.new_state);
        out.push(fx.window);
        let Some((to, m)) = fx.forward else {
            return out;
        };
        (from, at, input) = (Some(at), to, Input::Internal(m));
    }
}

fn register(kind: Kind, p: AccountId, now_ms: u64) -> Input {
    Input::Public(Msg::Register {
        kind,
        program: p,
        fields: fields(),
        now_ms,
    })
}

#[test]
fn register_sets_window_on_first_hop_only() {
    let (a, p) = (id(1), id(2));
    for (kind, hops) in [(Kind::Deployer, 3), (Kind::ThirdParty, 4)] {
        let mut c = Chain::new(&[a, p]);
        let w = windows(&mut c, a, register(kind, p, NOW));
        assert_eq!(w.len(), hops);
        assert_eq!(w[0], Some((NOW, NOW + 600_000)));
        assert!(
            w[1..].iter().all(Option::is_none),
            "later hop set a window: {w:?}"
        );
    }
}

#[test]
fn update_sets_window_on_first_hop_only() {
    let (a, p) = (id(1), id(2));
    let mut c = Chain::new(&[a, p]);
    c.send(a, register(Kind::Deployer, p, NOW)).unwrap();
    let patch = Patch {
        version: Some("0.2.0".into()),
        ..Patch::default()
    };
    let w = windows(
        &mut c,
        a,
        Input::Public(Msg::Update {
            kind: Kind::Deployer,
            program: p,
            patch,
            now_ms: NOW + 5,
        }),
    );
    assert_eq!(w, vec![Some((NOW + 5, NOW + 5 + 600_000)), None]);
}

#[test]
fn outcome_window_equals_first_hop_window() {
    let (a, p) = (id(1), id(2));
    let mut c = Chain::new(&[a, p]);
    let o = c.send(a, register(Kind::Deployer, p, NOW)).unwrap();
    assert_eq!(o.window, Some((NOW, NOW + 600_000)));
}

#[test]
fn stored_timestamps_are_the_signed_now_ms() {
    let (a, p) = (id(1), id(2));
    let mut c = Chain::new(&[a, p]);
    c.send(a, register(Kind::Deployer, p, NOW)).unwrap();
    let e = c.account(p).unwrap().canonical.unwrap();
    assert_eq!((e.registered_at_ms, e.updated_at_ms), (NOW, NOW));
    let patch = Patch {
        version: Some("0.2.0".into()),
        ..Patch::default()
    };
    c.send(
        a,
        Input::Public(Msg::Update {
            kind: Kind::Deployer,
            program: p,
            patch,
            now_ms: NOW + 7,
        }),
    )
    .unwrap();
    let e = c.account(p).unwrap().canonical.unwrap();
    assert_eq!((e.registered_at_ms, e.updated_at_ms), (NOW, NOW + 7));
}

#[test]
fn window_does_not_overflow_near_u64_max() {
    let (a, p) = (id(1), id(2));
    let mut c = Chain::new(&[a, p]);
    let o = c
        .send(a, register(Kind::Deployer, p, u64::MAX - 1))
        .unwrap();
    assert_eq!(o.window, Some((u64::MAX - 1, u64::MAX)));
}
