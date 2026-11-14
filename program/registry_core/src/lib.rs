//! Rules and data model of the LEZ program registry. No LEZ or host dependency.

pub mod codec;
pub mod ctx;
pub mod events;
pub mod handler;
pub mod limits;
pub mod msg;
pub mod patch;
pub mod records;
pub mod seeds;

pub use codec::{DecodeError, decode_record, encode_record};
pub use ctx::{Ctx, Effects};
pub use events::{Event, Registered, RegistryEvent, Updated};
pub use handler::{Input, RegError, WINDOW_MS, entry_addr, handle, root_addr};
pub use limits::{LimitError, validate_fields};
pub use msg::{EntryFields, Internal, Msg};
pub use patch::{Patch, apply_patch, check_patch};
pub use records::*;
