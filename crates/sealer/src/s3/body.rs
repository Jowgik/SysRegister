//! The bytes of a head's object.

use base::id::Uuid;
use seal::head::SignedHead;
use seal::refusal::Refusal;

/// The bytes of a head's object before its signature: the block's head.
const HEAD_BYTES: usize = 32;

/// The bytes of the object body a head is uploaded as: the head's 32 bytes then the signature's 64.
///
/// # Errors
/// `CountBeyondRange` when the length does not fit a u64.
pub fn body_bytes(head: &SignedHead) -> Result<u64, Refusal> {
    u64::try_from(body(head).len()).map_err(|_beyond| Refusal::CountBeyondRange)
}

pub(super) fn body(head: &SignedHead) -> Vec<u8> {
    [head.head().head().as_slice(), head.signature().as_slice()].concat()
}

pub(super) fn parse_body(wall: Uuid, number: i64, bytes: &[u8]) -> Result<SignedHead, Refusal> {
    // A body shorter than a head holds no whole head: the head's own refusal, a leaf that is not 32 bytes, not the signature's.
    let (head, signature) = bytes.split_at_checked(HEAD_BYTES).ok_or(Refusal::from(base::refusal::Refusal::LeafNotThirtyTwoBytes))?;
    SignedHead::parse(wall, number, head, signature)
}
