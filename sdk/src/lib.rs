//! Client library for the LEZ program registry: every read and write the CLI
//! and the Core Module do goes through this crate (ADR-11).

pub mod config;
pub use config::Config;
pub mod chain;
pub use chain::{Chain, ChainError, RpcChain, TxStatus};
pub mod error;
pub use error::{SdkError, layout_reason, tx_reason};
pub mod author;
pub use author::{
    Checked, ListingChange, ListingSource, check_listing, check_manifest, plan_listing,
    publish_listing,
};
pub mod idl;
pub mod listing;
pub use listing::{
    Failure, ICON_SIZES, Icon, Link, Listing, ListingManifest, ManifestError, Pointer, Rgba,
    Screenshot, cached_icon, fetch_icon, fetch_listing, fetch_listing_at, icon_path, icon_rgba,
    listing_cache_dir, store_icon,
};
pub mod loader;
pub use idl::{IdlStatus, fetch_idl};
pub mod resolve;
pub use resolve::{Freshness, Label, Resolved, freshness_name, kind_name, resolve};
pub mod index;
pub use index::{Index, Indexed, sync};
pub mod search;
pub use search::{Hit, Query, by_author, search, third_party};
pub mod offline;
pub use offline::{
    Row, Source, list, list_at, resolve_or_cache, resolve_or_cache_at, rows, rows_at,
};
pub mod disclosure;
pub use disclosure::{DISCLOSURES, announce, host_of};
pub mod stats;
pub use stats::{Stats, parse_exclude, stats, stats_with_marks};
pub mod marks;
pub use marks::{
    Mark, Outcome, Reason, Results, TrustState, is_trusted, key, local_mark, local_result,
    result_for, result_json, set_mark, set_result, trust_state,
};
pub mod storage;
pub use storage::{
    BlobError, Blobs, Cid, CtlBlobs, MemBlobs, Pinned, canonical_json, idl_sha256, pin_entry,
    publish_idl, upload_archive,
};
pub mod manifest;
pub use manifest::{Action, Manifest, plan};
pub mod write;
pub use write::{
    Effect, KeysAvailable, Plan, Quote, Receipt, RegisterArgs, Submit, UpdateArgs, Wallet,
    find_entry, keys_available, quote, quote_update, register, update,
};
pub mod doctor;
pub use doctor::{Check, Status, checks};
pub mod verify;
pub use verify::{
    MATCH_MEANS, Opts, Report, Sandbox, Scan, SourceOrigin, Verdict, VerifyError, archive,
    fetch_source, image_id, rebuild, rebuild_with, scan, user_elf, verify, verify_with,
};
