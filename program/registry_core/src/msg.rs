//! Messages. `Msg` is the public interface (root call only, ADR-16). `Internal` carries the hops
//! between registry actors and is never decoded from a root call. SPEL reads `Msg` for the IDL.

use crate::patch::Patch;
use crate::records::{AccountId, BuildConfig, Entry, Kind};
use borsh::{BorshDeserialize, BorshSerialize};

/// What an author supplies for a new entry. Limits are checked by `limits::validate_fields`.
#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct EntryFields {
    /// Printable ASCII 0x20 to 0x7E, no leading or trailing space. 1 to 64 bytes.
    pub name: String,
    /// Required. Max 32 bytes.
    pub version: String,
    /// Display name of the author. Max 64 bytes.
    pub author_label: String,
    /// Required. Max 512 bytes.
    pub description: String,
    /// Up to 8 tags. Each max 24 bytes.
    pub tags: Vec<String>,
    /// IDL pointer, a Logos Storage CID. Max 128 bytes.
    pub idl_cid: String,
    /// SHA-256 of the IDL bytes.
    pub idl_sha256: [u8; 32],
    /// Image the entry describes.
    pub image_id: [u8; 32],
    /// Repository URL. Max 200 bytes.
    pub source_url: String,
    /// Commit hash, hex. Max 64 bytes.
    pub source_commit: String,
    /// Source archive CID on Logos Storage. Max 128 bytes.
    pub source_cid: Option<String>,
    /// SHA-256 of that archive.
    pub source_sha256: Option<[u8; 32]>,
    pub build: BuildConfig,
    /// Listing manifest pointer, a Logos Storage CID. Empty means no listing. Max 128 bytes.
    pub listing_cid: String,
    /// SHA-256 of the canonical listing manifest.
    pub listing_sha256: [u8; 32],
}

/// Public messages, sent by a transaction to the author actor `(A, REG)`.
#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub enum Msg {
    /// Create an entry about `program`. `now_ms` opens the timestamp window (ADR-05).
    Register {
        kind: Kind,
        program: AccountId,
        fields: EntryFields,
        now_ms: u64,
    },
    /// Patch an entry that the signer authored. Name and identity fields are not patchable.
    Update {
        kind: Kind,
        program: AccountId,
        patch: Patch,
        now_ms: u64,
    },
    // append new variants at the end only
}

/// Hop messages between registry actors. Each handler checks the sender.
#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub enum Internal {
    /// Author actor to Root. `entry` has no `seq` or list pointers yet.
    Append { entry: Entry },
    /// Root to slot `(P, REG)`. `entry` now carries `seq` and `prev_global`.
    Place { entry: Entry },
    /// Slot to third-party PDA.
    Store { entry: Entry },
    /// Author actor to slot or PDA. Patches fields, bumps revision and `updated_at_ms`.
    Apply { patch: Patch, now_ms: u64 },
    // append new variants at the end only
}
