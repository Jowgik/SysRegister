//! Carries a data key in its wrapped form.

use crate::keys::identity::ValueId;
use crate::keys::wrap_key::WrapKey;
use crate::refusal::Refusal;
use zeroize::Zeroizing;

impl WrapKey {
    fn wrapping_secret(&self) -> Result<&[u8; 32], Refusal> {
        self.secret.as_slice().try_into().map_err(|_not_32| Refusal::ValueKeyUnusable)
    }

    /// The data key `data` wrapped under this wall's wrapping key, its nonce derived from the value: the bytes the key service's
    /// database holds.
    ///
    /// # Errors
    /// `ValueKeyUnusable` or `ValueSealFailed`, as ring refuses a key or the plaintext.
    pub(super) fn wrapped(&self, value: &ValueId, data: &[u8; 32]) -> Result<Vec<u8>, Refusal> {
        let wrap_nonce = self.nonce("jowgik.personal.wrap-nonce.1", value);
        let mut wrapped = data.to_vec();
        Self::seal_bytes(self.wrapping_secret()?, wrap_nonce, &mut wrapped)?;
        Ok(wrapped)
    }

    /// The data key `wrapped` holds, unwrapped under this wall's key.
    ///
    /// # Errors
    /// `ValueKeyUnusable` or `ValueSealFailed`, as ring refuses a key or the tag does not hold.
    pub(in crate::keys) fn unwrapped(&self, value: &ValueId, wrapped: &[u8]) -> Result<Zeroizing<[u8; 32]>, Refusal> {
        let wrap_nonce = self.nonce("jowgik.personal.wrap-nonce.1", value);
        let mut opened = Zeroizing::new(wrapped.to_vec());
        Self::open_bytes(self.wrapping_secret()?, wrap_nonce, &mut opened)?;
        let data: [u8; 32] = opened.as_slice().try_into().map_err(|_not_32| Refusal::ValueSealFailed)?;
        Ok(Zeroizing::new(data))
    }
}
