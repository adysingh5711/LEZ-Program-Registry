//! Rules and data model of the LEZ program registry. No LEZ or host dependency.

pub mod codec;
pub mod records;
pub mod seeds;

pub use codec::{DecodeError, decode_record, encode_record};
pub use records::*;
