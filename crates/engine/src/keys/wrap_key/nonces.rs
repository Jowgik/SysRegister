//! Derives the nonces of a personal value.

use crate::keys::identity::ValueId;
use crate::keys::wrap_key::WrapKey;
use crate::keys::wrap_key::hmac_key::hmac_key;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use zeroize::Zeroizing;

/// The bytes one AEAD nonce takes (AES-GCM's 96 bits, `U12` below).
pub(super) const NONCE: usize = 12;

impl WrapKey {
    /// The `label`ed 32 bytes derived for `value`: a nonce's source, from the wrapping key and the value's identity, so the same
    /// value seals to the same bytes whatever key service holds its data key.
    fn derive(&self, label: &str, value: &ValueId) -> Zeroizing<[u8; 32]> {
        let mut out = [0_u8; 32];
        let mut mac = Hmac::<Sha256>::new(&hmac_key(&self.secret));
        mac.update(label.as_bytes());
        mac.update(&value.encode());
        let finished = mac.finalize().into_bytes();
        for (slot, byte) in out.iter_mut().zip(finished.iter()) {
            *slot = *byte;
        }
        Zeroizing::new(out)
    }

    /// The nonce of `label` for `value`: the first `NONCE` bytes of its derivation.
    pub(super) fn nonce(&self, label: &str, value: &ValueId) -> [u8; NONCE] {
        let bytes = self.derive(label, value);
        let mut nonce = [0_u8; NONCE];
        for (slot, byte) in nonce.iter_mut().zip(bytes.iter()) {
            *slot = *byte;
        }
        nonce
    }

    /// The nonce of the `copy`th copy of `value` one stored command holds: the value's own nonce for the first, the nonce a fact row
    /// is sealed with, so the first copy is the fact row's bytes; for each later copy of the same value a nonce of its own, derived
    /// from the wrapping key, the value and the copy's number, so two plaintexts stated under one identity never share a nonce
    /// under its one key.
    pub(super) fn copy_nonce(&self, value: &ValueId, copy: u64) -> [u8; NONCE] {
        match copy {
            0 => self.nonce("jowgik.personal.value-nonce.1", value),
            later => {
                let mut mac = Hmac::<Sha256>::new(&hmac_key(&self.secret));
                mac.update(b"jowgik.personal.copy-nonce.1");
                mac.update(&value.encode());
                mac.update(&later.to_be_bytes());
                let finished = mac.finalize().into_bytes();
                let mut nonce = [0_u8; NONCE];
                for (slot, byte) in nonce.iter_mut().zip(finished.iter()) {
                    *slot = *byte;
                }
                nonce
            }
        }
    }
}
