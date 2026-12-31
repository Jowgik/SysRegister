//! The nonce that ties an ID token to a device's key.

use base::hashed::digest;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

/// The nonce an ID token asked for the device key `device` holds: base64url(SHA-256(the key's 32 bytes)).
#[must_use]
pub fn nonce_of(device: &[u8; 32]) -> String {
    URL_SAFE_NO_PAD.encode(digest(&[device]))
}
