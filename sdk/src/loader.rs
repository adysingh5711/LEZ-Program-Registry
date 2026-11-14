//! The program loader's header, read from actor state `(P, LOADER)`.
//!
//! Layout is Borsh of LEE's `LoaderEntry::Header(ProgramHeader)`:
//! tag 0, `image_id` (8 x u32 little endian = 32 bytes), `program_first_segment` (32), `immutable` (1).
//! Types: logos-execution-zone `lee/state_machine/core/src/program/mod.rs:516` (`ProgramHeader`),
//! `:29` (`PROGRAM_LOADER_ACCOUNT_ID`). Our own decode, so the SDK needs no `lee_core` build.

use crate::chain::{Chain, Result};
use crate::config::Id;

/// The loader's program id, `PROGRAM_LOADER_ACCOUNT_ID` (`[0xFE; 32]`).
pub const LOADER_ID: Id = [0xFE; 32];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    /// Same 32 bytes as `Entry::image_id` (risc0 digest bytes).
    pub image_id: [u8; 32],
    pub first_segment: Id,
    pub immutable: bool,
}

/// `None` when the bytes are not a header (a segment, junk, wrong length, bad bool).
pub fn decode_header(b: &[u8]) -> Option<Header> {
    let [0, rest @ ..] = b else { return None };
    let (image_id, rest) = rest.split_first_chunk::<32>()?;
    let (first_segment, rest) = rest.split_first_chunk::<32>()?;
    let immutable = match rest {
        [0] => false,
        [1] => true,
        _ => return None,
    };
    Some(Header { image_id: *image_id, first_segment: *first_segment, immutable })
}

/// The loader header of program account `p`, `None` when `p` holds no program.
pub fn read_header(chain: &impl Chain, p: Id) -> Result<Option<Header>> {
    Ok(chain.get_actor_state(p, LOADER_ID)?.and_then(|b| decode_header(&b)))
}

#[cfg(test)]
pub(crate) fn encode_header(h: &Header) -> Vec<u8> {
    [&[0u8][..], &h.image_id, &h.first_segment, &[h.immutable as u8]].concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_round_trip_and_rejects() {
        let h = Header { image_id: [7; 32], first_segment: [8; 32], immutable: true };
        let b = encode_header(&h);
        assert_eq!(b.len(), 66);
        assert_eq!(decode_header(&b), Some(h));
        assert_eq!(decode_header(&b[..65]), None);
        assert_eq!(decode_header(&[b.clone(), vec![0]].concat()), None);
        let mut segment = b.clone();
        segment[0] = 1;
        assert_eq!(decode_header(&segment), None);
        let mut bad_bool = b;
        bad_bool[65] = 2;
        assert_eq!(decode_header(&bad_bool), None);
    }
}
