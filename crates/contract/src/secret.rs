//! Secret bytes (ADR 0005 section 4; design.md E1): the one maker of every secret the front and the `jowgik` command hold, an
//! origin key's Ed25519 secret and the sealer's seed alike. Its bytes are read from the system's randomness, never made from an id
//! (a version 7 id's leading bits are its time), and wiped when their one owner drops them.

use crate::refusal::Refusal;
use std::io::Read as _;
use zeroize::Zeroizing;

/// The bytes of a secret: an Ed25519 secret and a sealer's seed are each 32.
pub const BYTES: usize = 32;

/// Where the system's randomness is read: the kernel's generator, never blocking once seeded.
const RANDOM: &str = "/dev/urandom";

/// 32 bytes of the system's randomness, held in a `Zeroizing` so they are wiped on drop and a `Debug` shows none of them.
///
/// # Errors
/// `RandomUnread` when the system's randomness cannot be opened or read whole.
pub fn drawn() -> Result<Zeroizing<[u8; BYTES]>, Refusal> {
    let mut bytes = Zeroizing::new([0_u8; BYTES]);
    std::fs::File::open(RANDOM).and_then(|mut random| random.read_exact(bytes.as_mut_slice())).map_err(|_unread| Refusal::RandomUnread)?;
    Ok(bytes)
}
