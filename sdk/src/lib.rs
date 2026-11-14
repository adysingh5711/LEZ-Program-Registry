//! Client library for the LEZ program registry: every read and write the CLI
//! and the Core Module do goes through this crate (ADR-11).

pub mod config;
pub use config::Config;
