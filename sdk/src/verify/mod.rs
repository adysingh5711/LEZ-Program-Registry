//! Reproducible builds and, later, verification of registered programs.

pub mod rebuild;
pub use rebuild::{image_id, rebuild};
