//! On-chain records. Every record is one variant of [`State`], so the Borsh variant index is the
//! tag and one type describes every account the program owns (ADR-01).
//!
//! Field limits are written as doc comments (`max N bytes`). The SPEL IDL generator copies them
//! into `idl/registry.json`. They are enforced by the handlers, not by this crate.

use borsh::{BorshDeserialize, BorshSerialize};

/// The only layout version that this crate reads and writes. Every record carries it right after
/// the tag, so a reader can refuse a newer layout before it parses the rest.
pub const LAYOUT: u8 = 2;

/// A LEZ account id. The generator types this name as `account_id`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, BorshSerialize, BorshDeserialize)]
pub struct AccountId(pub [u8; 32]);

/// The state of one registry account. Variant index = tag byte (0, 1, 2).
///
/// Addresses: slot and author index are at actor (X, registry), the account X itself. A third-party
/// entry is at the PDA with seed sha256("lpr:tp:v1" || program || author). Root is at the PDA with
/// seed sha256("lpr:root:v1"). A PDA is sha256(prefix || registry program id || seed).
#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub enum State {
    /// Tag 0. Slot for program X and author index for author X, at actor (X, registry).
    Account(AccountRecord),
    /// Tag 1. Entry about program P by author A, at a PDA of the registry.
    ThirdParty(Entry),
    /// Tag 2. Head and length of the global list, at a PDA of the registry.
    Root(Root),
    // append new variants at the end only
}

/// A record as read from chain. Same type as [`State`].
pub type Record = State;

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct AccountRecord {
    /// Layout version, starts at 1.
    pub layout: u8,
    /// The deployer entry, stored at actor (program, registry). Present only for a registered program.
    pub canonical: Option<Entry>,
    /// Newest third-party entry about this account. A third-party entry lives at the registry PDA with seed sha256("lpr:tp:v1" || program || author).
    pub tp_head: Option<AccountId>,
    /// Number of third-party entries about this account.
    pub tp_count: u32,
    /// Newest entry authored by this account.
    pub author_head: Option<AccountId>,
    /// Number of entries authored by this account.
    pub author_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Root {
    /// Layout version, starts at 1.
    pub layout: u8,
    /// Newest entry of the global list. This record lives at the registry PDA with seed sha256("lpr:root:v1").
    pub head: Option<AccountId>,
    /// Number of entries in the global list.
    pub count: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub enum Kind {
    /// Variant index 0.
    Deployer,
    /// Variant index 1.
    ThirdParty,
}

/// Build configuration that `cargo risczero build` needs to reproduce the ELF.
#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct BuildConfig {
    /// Builder image reference, tag or digest. Max 96 bytes.
    pub builder: String,
    /// Path of the guest manifest. Max 128 bytes.
    pub manifest_path: String,
    /// Binary name. Max 64 bytes.
    pub bin: String,
    /// Cargo features. Max 128 bytes.
    pub features: String,
    /// Built with `--locked`.
    pub locked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Entry {
    /// Layout version, starts at 1. Also checked for a stand-alone third-party entry.
    pub layout: u8,
    pub kind: Kind,
    /// The program account id.
    pub program: AccountId,
    /// Image the entry describes. Lets clients detect a repointed loader header.
    pub image_id: [u8; 32],
    /// Proven signer. The only account that can update.
    pub author: AccountId,
    /// Printable ASCII, required. Max 64 bytes.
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
    /// SHA-256 of the canonical listing manifest. Ignored when `listing_cid` is empty.
    pub listing_sha256: [u8; 32],
    /// Chain-enforced window time of the registration, in ms.
    pub registered_at_ms: u64,
    /// Same, for the last update.
    pub updated_at_ms: u64,
    /// Incremented by each update.
    pub revision: u32,
    /// Position in the global list.
    pub seq: u64,
    /// Previous entry in the global list.
    pub prev_global: Option<AccountId>,
    /// Previous entry by the same author.
    pub prev_by_author: Option<AccountId>,
    /// Previous third-party entry about the same program.
    pub prev_third_party: Option<AccountId>,
}
