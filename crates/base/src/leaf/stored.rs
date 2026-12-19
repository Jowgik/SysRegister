//! The check of a leaf read from its stored bytes.

use crate::refusal::Refusal;

/// A stored leaf.
///
/// # Errors
/// `LeafNotThirtyTwoBytes` when it is not 32 bytes.
pub fn parse(bytes: &[u8]) -> Result<[u8; 32], Refusal> {
    <[u8; 32]>::try_from(bytes).map_err(|_wrong_length| Refusal::LeafNotThirtyTwoBytes)
}
