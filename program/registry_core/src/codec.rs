//! Strict encode and decode of [`State`]. A blob is: tag (variant index), layout byte, fields.

use crate::records::{LAYOUT, State};
use borsh::BorshDeserialize;

/// Number of [`State`] variants. Raise it when a variant is appended.
const VARIANTS: u8 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// Fewer than two bytes: no tag or no layout byte.
    Empty,
    /// The tag is not a [`State`] variant.
    WrongTag(u8),
    /// The layout byte is not one this crate reads.
    UnsupportedLayout(u8),
    /// The fields do not parse, or bytes remain after the record.
    Malformed(String),
}

impl core::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Empty => f.write_str("record is shorter than tag and layout"),
            Self::WrongTag(t) => write!(f, "unknown record tag {t}"),
            Self::UnsupportedLayout(n) => write!(f, "unsupported layout version {n}"),
            Self::Malformed(e) => write!(f, "malformed record: {e}"),
        }
    }
}

impl std::error::Error for DecodeError {}

pub fn encode_record(s: &State) -> Vec<u8> {
    borsh::to_vec(s).expect("Borsh to a Vec cannot fail")
}

/// Tag and layout are checked before the fields, so a newer layout reports as such.
/// Trailing bytes are refused.
pub fn decode_record(bytes: &[u8]) -> Result<State, DecodeError> {
    let [tag, layout, ..] = *bytes else {
        return Err(DecodeError::Empty);
    };
    if tag >= VARIANTS {
        return Err(DecodeError::WrongTag(tag));
    }
    if layout != LAYOUT {
        return Err(DecodeError::UnsupportedLayout(layout));
    }
    State::try_from_slice(bytes).map_err(|e| DecodeError::Malformed(e.to_string()))
}
