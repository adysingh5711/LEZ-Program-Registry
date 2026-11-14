//! The program loader's header, read from actor state `(P, LOADER)`.
//!
//! Layout is Borsh of LEE's `LoaderEntry::Header(ProgramHeader)`:
//! tag 0, `image_id` (8 x u32 little endian = 32 bytes), `program_first_segment` (32), `immutable` (1).
//! Types: logos-execution-zone `lee/state_machine/core/src/program/mod.rs:516` (`ProgramHeader`),
//! `:29` (`PROGRAM_LOADER_ACCOUNT_ID`). Our own decode, so the SDK needs no `lee_core` build.

use crate::chain::{Chain, ChainError, Result};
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
    Some(Header {
        image_id: *image_id,
        first_segment: *first_segment,
        immutable,
    })
}

/// The loader header of program account `p`, `None` when `p` holds no program.
pub fn read_header(chain: &impl Chain, p: Id) -> Result<Option<Header>> {
    Ok(chain
        .get_actor_state(p, LOADER_ID)?
        .and_then(|b| decode_header(&b)))
}

/// The loader allows at most this many segments per program (`MAX_PROGRAM_SEGMENTS`, `program/mod.rs:32`).
pub const MAX_PROGRAM_SEGMENTS: usize = 20;

/// Borsh of `LoaderEntry::Segment(ProgramSegment)`: tag 1, `bytecode` (u32 length, bytes),
/// `next_segment` (`Option<AccountId>`: 0, or 1 and 32 bytes). `None` when the bytes are not a segment.
fn decode_segment(b: &[u8]) -> Option<(&[u8], Option<Id>)> {
    let [1, rest @ ..] = b else { return None };
    let (len, rest) = rest.split_first_chunk::<4>()?;
    let (code, rest) = rest.split_at_checked(u32::from_le_bytes(*len) as usize)?;
    match rest {
        [0] => Some((code, None)),
        [1, next @ ..] => Some((code, Some(*<&[u8; 32]>::try_from(next).ok()?))),
        _ => None,
    }
}

/// The program's ELF as the loader holds it: the segments from the header's first segment, concatenated.
/// `None` when `p` holds no program. Same walk as the loader's `get_program_via` (`program/mod.rs:795`).
pub fn read_deployed_elf(chain: &impl Chain, p: Id) -> Result<Option<Vec<u8>>> {
    let Some(h) = read_header(chain, p)? else {
        return Ok(None);
    };
    let bad = |m: String| ChainError(format!("program {}: {m}", bs58::encode(p).into_string()));
    let (mut elf, mut next) = (Vec::new(), Some(h.first_segment));
    for _ in 0..=MAX_PROGRAM_SEGMENTS {
        let Some(id) = next else { return Ok(Some(elf)) };
        let state = chain
            .get_actor_state(id, LOADER_ID)?
            .ok_or_else(|| bad("a segment is missing".into()))?;
        let (code, n) =
            decode_segment(&state).ok_or_else(|| bad("a segment does not decode".into()))?;
        elf.extend_from_slice(code);
        next = n;
    }
    Err(bad(format!("more than {MAX_PROGRAM_SEGMENTS} segments")))
}

#[cfg(test)]
pub(crate) fn encode_header(h: &Header) -> Vec<u8> {
    [
        &[0u8][..],
        &h.image_id,
        &h.first_segment,
        &[h.immutable as u8],
    ]
    .concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segment(code: &[u8], next: Option<Id>) -> Vec<u8> {
        let mut b = vec![1];
        b.extend((code.len() as u32).to_le_bytes());
        b.extend(code);
        match next {
            None => b.push(0),
            Some(n) => b.extend([&[1u8][..], &n].concat()),
        }
        b
    }

    #[test]
    fn deployed_elf_walks_the_chain() {
        use crate::chain::MemChain;
        let c = MemChain::default();
        let h = Header {
            image_id: [0; 32],
            first_segment: [1; 32],
            immutable: false,
        };
        c.set_state([9; 32], LOADER_ID, encode_header(&h));
        assert_eq!(read_deployed_elf(&c, [8; 32]).unwrap(), None);
        // a segment missing
        assert!(read_deployed_elf(&c, [9; 32]).is_err());
        c.set_state([1; 32], LOADER_ID, segment(b"ab", Some([2; 32])));
        c.set_state([2; 32], LOADER_ID, segment(b"cde", None));
        assert_eq!(read_deployed_elf(&c, [9; 32]).unwrap().unwrap(), b"abcde");
        // a loop never ends: refused at the cap
        c.set_state([2; 32], LOADER_ID, segment(b"x", Some([1; 32])));
        assert!(
            read_deployed_elf(&c, [9; 32])
                .unwrap_err()
                .0
                .contains("more than 20")
        );
        // junk and a header in a segment slot
        c.set_state([2; 32], LOADER_ID, vec![1, 255, 255, 255, 255]);
        assert!(read_deployed_elf(&c, [9; 32]).is_err());
    }

    #[test]
    fn header_round_trip_and_rejects() {
        let h = Header {
            image_id: [7; 32],
            first_segment: [8; 32],
            immutable: true,
        };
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
