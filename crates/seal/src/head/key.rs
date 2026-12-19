//! The check of the sealer's public key.

use crate::refusal::Refusal;
use ed25519_dalek::VerifyingKey;

/// A key as stored or configured: 32 bytes that are a valid Ed25519 public key.
///
/// # Errors
/// `SealerKeyNotValid` when the bytes are not 32 or not a valid key.
pub fn sealer_key(bytes: &[u8]) -> Result<VerifyingKey, Refusal> {
    let held = <[u8; 32]>::try_from(bytes).map_err(|_length| Refusal::SealerKeyNotValid)?;
    VerifyingKey::from_bytes(&held).map_err(|_invalid| Refusal::SealerKeyNotValid)
}
