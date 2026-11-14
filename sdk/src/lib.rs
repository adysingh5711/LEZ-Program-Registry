//! Client library for the LEZ program registry: every read and write the CLI
//! and the Core Module do goes through this crate (ADR-11).

pub mod config;
pub use config::Config;
pub mod chain;
pub use chain::{Chain, ChainError, RpcChain, TxStatus};
pub mod error;
pub use error::{SdkError, tx_reason};
pub mod loader;
pub mod resolve;
pub use resolve::{Freshness, Resolved, resolve};
pub mod index;
pub use index::{Index, Indexed, sync};
pub mod search;
pub use search::{Hit, Query, by_author, search, third_party};
