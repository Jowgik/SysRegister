//! Derives the wrapping key from a wall key's secret.

use crate::keys::value_keys::ValueKeys;
use crate::keys::wrap_key::WrapKey;
use crate::keys::wrap_key::hmac_key::hmac_key;
use base::id::Uuid;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::sync::Arc;
use zeroize::{Zeroize, Zeroizing};

impl WrapKey {
    /// The wrapping key of `wall`, derived from the wall key's secret by a domain separation (`NAME`), so a tag's key and a
    /// value's key are never the same bytes. This key holds no personal value's key yet.
    #[must_use]
    pub fn derived(wall: Uuid, wall_secret: [u8; 32]) -> Self {
        Self::derived_with(wall, wall_secret, Arc::new(std::sync::Mutex::new(ValueKeys::none())))
    }

    /// The wrapping key of `wall` over `values`, the key service's memory of its own database: the one maker beside `derived`.
    #[must_use]
    pub(in crate::keys) fn derived_with(wall: Uuid, mut wall_secret: [u8; 32], values: Arc<std::sync::Mutex<ValueKeys>>) -> Self {
        let mut secret = [0_u8; 32];
        let mut mac = Hmac::<Sha256>::new(&hmac_key(&wall_secret));
        mac.update(NAME.as_bytes());
        mac.update(wall.as_bytes());
        let out = mac.finalize().into_bytes();
        for (slot, byte) in secret.iter_mut().zip(out.iter()) {
            *slot = *byte;
        }
        wall_secret.zeroize();
        Self { wall, secret: Zeroizing::new(secret), values }
    }
}

/// Names the wrapping key's derivation, so a value's key can never be read as a row tag's.
const NAME: &str = "jowgik.personal.wrap.1";

#[cfg(test)]
mod tests {
    use super::*;

    /// The wrapping key is the known HMAC-SHA-256 of the domain separation and the wall, keyed by the 32-byte secret: the
    /// infallible `Hmac::new` path gives the same value `new_from_slice` gave.
    #[test]
    fn the_wrapping_key_is_the_known_hmac_of_the_wall() -> Result<(), String> {
        let wall = Uuid::from_bytes([0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10]);
        let key = WrapKey::derived(wall, [7_u8; 32]);
        let known: [u8; 32] = [
            0x96, 0x04, 0x8d, 0x4d, 0x12, 0x6f, 0x52, 0xa5, 0xf2, 0x7a, 0x57, 0x50, 0xcf, 0x43, 0xdf, 0x44,
            0x28, 0xc5, 0x0c, 0x26, 0x98, 0x94, 0x80, 0x6d, 0xc3, 0x7d, 0x95, 0xe8, 0xe5, 0x65, 0xce, 0x51,
        ];
        if key.secret.as_slice() != known.as_slice() {
            return Err(format!("the wrapping key is {:?}, not the known HMAC", key.secret.as_slice()));
        }
        Ok(())
    }
}
