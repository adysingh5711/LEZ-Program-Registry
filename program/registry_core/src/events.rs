//! Events. The final hop of each flow emits one, from the actor whose state changed. The indexer
//! records the emitting program, not the account, so every event names its accounts. SPEL reads this
//! module for the IDL (`--events events`): one `impl RegistryEvent for <Struct>` per event.

use crate::records::{AccountId, Kind};
use borsh::{BorshDeserialize, BorshSerialize};
use sha2::{Digest, Sha256};

/// Event namespace. The selector of an event is `sha256("lez_registry::<NAME>")[..8]`.
pub const NAMESPACE: &str = "lez_registry";

/// Selector and Borsh payload, as the guest hands them to the chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub selector: [u8; 8],
    pub data: Vec<u8>,
}

pub fn selector(name: &str) -> [u8; 8] {
    let d = Sha256::digest(format!("{NAMESPACE}::{name}").as_bytes());
    d[..8].try_into().expect("a sha256 digest has 32 bytes")
}

pub trait RegistryEvent: BorshSerialize {
    const NAME: &'static str;

    fn to_event(&self) -> Event {
        Event {
            selector: selector(Self::NAME),
            data: borsh::to_vec(self).expect("Borsh to a Vec cannot fail"),
        }
    }
}

/// Emitted when an entry is stored: by the slot `(P, REG)` for a deployer entry, by the third-party
/// PDA for a third-party entry.
#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Registered {
    pub program: AccountId,
    pub author: AccountId,
    pub kind: Kind,
    /// Position in the global list.
    pub seq: u64,
}

impl RegistryEvent for Registered {
    const NAME: &'static str = "Registered";
}

/// Emitted when the author's patch is applied.
#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Updated {
    pub program: AccountId,
    pub author: AccountId,
    pub kind: Kind,
    /// Revision after the update.
    pub revision: u32,
}

impl RegistryEvent for Updated {
    const NAME: &'static str = "Updated";
}
