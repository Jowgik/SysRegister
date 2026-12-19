//! Makes HMAC's key block of a secret.

use hmac::Hmac;
use sha2::Sha256;

/// HMAC-SHA-256's key for a 32-byte secret: the secret first, zeros to the hash's 64-byte block, the padding HMAC itself makes
/// (`get_der_key`). `Hmac::new` takes that block and cannot refuse it, so the derivation has one path and no weaker key.
pub(super) fn hmac_key(secret: &[u8; 32]) -> hmac::digest::Key<Hmac<Sha256>> {
    let mut key = [0_u8; 64];
    for (slot, byte) in key.iter_mut().zip(secret.iter()) {
        *slot = *byte;
    }
    key.into()
}
