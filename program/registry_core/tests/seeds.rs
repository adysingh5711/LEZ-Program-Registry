//! Our PDA derivation must equal LEZ's own `AccountId::for_public_pda`.
//! `tests/vectors.json` is the same data for the SDK. Regenerate: UPDATE_VECTORS=1.

use lee_core::{account::AccountId as LezId, program::PdaSeed};
use registry_core::{AccountId, seeds::*};
use serde_json::{Value, json};

fn id(n: u8) -> AccountId {
    AccountId([n; 32])
}

/// 5 fixed inputs: Root, two third-party slots, two arbitrary seeds.
fn cases() -> Vec<(&'static str, AccountId, [u8; 32])> {
    vec![
        ("root", id(1), root_seed()),
        ("tp", id(1), tp_seed(&id(2), &id(3))),
        ("tp-swapped", id(1), tp_seed(&id(3), &id(2))),
        ("zero", AccountId([0; 32]), [0; 32]),
        ("ff", id(0xff), [0xff; 32]),
    ]
}

#[test]
fn pda_equals_lez_for_public_pda() {
    let mut out = Vec::new();
    for (name, owner, seed) in cases() {
        let ours = pda(&owner, &seed);
        let lez = LezId::for_public_pda(&LezId::new(owner.0), &PdaSeed::new(seed));
        assert_eq!(&ours.0, lez.value(), "{name}");
        out.push(json!({
            "name": name,
            "owner": hex::encode(owner.0),
            "seed": hex::encode(seed),
            "pda": hex::encode(ours.0),
        }));
    }
    let want = serde_json::to_string_pretty(&Value::Array(out)).unwrap() + "\n";
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/vectors.json");
    if std::env::var_os("UPDATE_VECTORS").is_some() {
        std::fs::write(path, &want).unwrap();
    }
    assert_eq!(
        std::fs::read_to_string(path).unwrap(),
        want,
        "vectors.json is stale"
    );
}

#[test]
fn seeds_are_distinct_and_ordered() {
    assert_ne!(root_seed(), tp_seed(&id(1), &id(1)));
    assert_ne!(tp_seed(&id(2), &id(3)), tp_seed(&id(3), &id(2)));
}
