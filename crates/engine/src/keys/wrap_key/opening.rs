//! Opens a sealed personal value.

use crate::keys::identity::ValueId;
use crate::keys::opened::Opened;
use crate::keys::wrap_key::WrapKey;
use crate::keys::wrap_key::sealing::SEALED;
use crate::refusal::Refusal;
use base::fact::FactValue;
use zeroize::Zeroizing;

impl WrapKey {
    /// The plaintext of the value `value` sealed as `blob` under `data`, or a refusal: the blob is no sealed value, or its tag does
    /// not hold.
    ///
    /// # Errors
    /// `ValueKeyUnusable` when ring refuses a key; `ValueSealFailed` when the blob is not a sealed value or its tag does not hold.
    pub(in crate::keys) fn open_with(&self, value: &ValueId, blob: &[u8], data: &[u8; 32]) -> Result<Zeroizing<Vec<u8>>, Refusal> {
        let (magic, sealed) = blob.split_first().ok_or(Refusal::ValueSealFailed)?;
        if *magic != SEALED {
            return Err(Refusal::ValueSealFailed);
        }
        let value_nonce = self.nonce("jowgik.personal.value-nonce.1", value);
        let mut opened = Zeroizing::new(sealed.to_vec());
        Self::open_bytes(data, value_nonce, &mut opened)?;
        Ok(opened)
    }

    /// The plaintext of `value`, from the key the service holds in memory; `ValueErased` when it holds none.
    ///
    /// # Errors
    /// `ValueErased` when no key is held for the value; `ValueKeyUnusable` or `ValueSealFailed` as the blob fails to open.
    pub fn open(&self, value: &ValueId, blob: &[u8]) -> Result<Zeroizing<Vec<u8>>, Refusal> {
        let data = self.cached(value).ok_or(Refusal::ValueErased)?;
        self.open_with(value, blob, &data)
    }

    /// The one opening path of a stored sealed value: `stored`, the value a fact row holds (the sealed bytes, never a plaintext),
    /// opened with the key of `value`, the identity it was sealed under. The value comes back as an `Opened`, a type of its own that
    /// no sealed bytes and no stored row can be made into except through this method; it is never stored: a rule judges it, or a
    /// granted read returns it, and it is wiped when dropped.
    ///
    /// # Errors
    /// `ValueSealFailed` when `stored` holds no bytes, is no sealed value or its tag does not hold; `ValueErased` when the key
    /// service holds no key for `value`; `ValueKeyUnusable` when the key is refused.
    pub fn opened(&self, value: &ValueId, stored: &FactValue) -> Result<Opened, Refusal> {
        let blob = stored.bytes_or(Refusal::ValueSealFailed)?;
        let plain = self.open(value, blob)?;
        Ok(Opened::of(value.clone(), plain))
    }
}
