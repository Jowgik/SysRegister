//! Runs the AEAD over bytes in place.

use crate::keys::wrap_key::WrapKey;
use crate::keys::wrap_key::nonces::NONCE;
use crate::refusal::Refusal;
use aes_gcm::aead::consts::U12;
use aes_gcm::{AeadInPlace, Aes256Gcm, Nonce};

impl WrapKey {
    /// The AEAD of a 32-byte key.
    ///
    /// # Errors
    /// `ValueKeyUnusable` when the cipher refuses the key length; it is 32 bytes, so it does not.
    fn aead(key: &[u8; 32]) -> Result<Aes256Gcm, Refusal> {
        <Aes256Gcm as aes_gcm::KeyInit>::new_from_slice(key.as_slice()).map_err(|_unusable| Refusal::ValueKeyUnusable)
    }

    /// `plain` sealed in place under `key` and `nonce`, no associated data: the ciphertext followed by the 16-byte tag.
    ///
    /// # Errors
    /// `ValueKeyUnusable` when the cipher refuses the key; `ValueSealFailed` when it refuses the plaintext.
    pub(super) fn seal_bytes(key: &[u8; 32], nonce: [u8; NONCE], plain: &mut Vec<u8>) -> Result<(), Refusal> {
        Self::aead(key)?.encrypt_in_place(&Nonce::<U12>::from(nonce), &[], plain).map_err(|_sealed| Refusal::ValueSealFailed)
    }

    /// `sealed` (ciphertext then tag) opened in place under `key` and `nonce`, no associated data: the plaintext is left in it.
    ///
    /// # Errors
    /// `ValueKeyUnusable` when the cipher refuses the key; `ValueSealFailed` when the tag does not hold.
    pub(super) fn open_bytes(key: &[u8; 32], nonce: [u8; NONCE], sealed: &mut Vec<u8>) -> Result<(), Refusal> {
        Self::aead(key)?.decrypt_in_place(&Nonce::<U12>::from(nonce), &[], sealed).map_err(|_sealed| Refusal::ValueSealFailed)
    }
}
