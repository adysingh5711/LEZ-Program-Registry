//! Slot, third-party and Root addresses. Identical in the guest and the SDK.
//! Cross-checked against LEZ's own derivation in `tests/seeds.rs`.

use crate::AccountId;
use sha2::{Digest, Sha256};

const ROOT_SEED: &[u8] = b"lpr:root:v1";
const TP_SEED: &[u8] = b"lpr:tp:v1";

/// Seed of the single Root account: sha256("lpr:root:v1").
pub fn root_seed() -> [u8; 32] {
    Sha256::digest(ROOT_SEED).into()
}

/// Seed of the third-party entry for program `p` by author `a`:
/// sha256("lpr:tp:v1" || p || a).
pub fn tp_seed(p: &AccountId, a: &AccountId) -> [u8; 32] {
    Sha256::new()
        .chain_update(TP_SEED)
        .chain_update(p.0)
        .chain_update(a.0)
        .finalize()
        .into()
}

/// Public PDA of `owner` for `seed`. Same bytes as LEZ `AccountId::for_public_pda`
/// (logos-execution-zone v0.4.0-rc3, lee/state_machine/core/src/program/mod.rs:152-168):
/// sha256(prefix(32) || owner(32) || seed(32)).
pub fn pda(owner: &AccountId, seed: &[u8; 32]) -> AccountId {
    const PREFIX: &[u8; 32] = b"/LEE/v0.2/AccountId/PDA/\x00\x00\x00\x00\x00\x00\x00\x00";
    AccountId(
        Sha256::new()
            .chain_update(PREFIX)
            .chain_update(owner.0)
            .chain_update(seed)
            .finalize()
            .into(),
    )
}
