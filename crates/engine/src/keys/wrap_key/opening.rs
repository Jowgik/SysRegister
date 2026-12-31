//! Opens a sealed personal value.

use crate::keys::identity::ValueId;
use crate::keys::opened::Opened;
use crate::keys::wrap_key::WrapKey;
use crate::keys::wrap_key::sealing::SEALED;
use crate::refusal::Refusal;
use base::fact::{FactType, FactValue};
use zeroize::Zeroizing;

impl WrapKey {
    /// The plaintext of the value `value` sealed as `blob` under `data`, or a refusal: the blob is no sealed value, or its tag does
    /// not hold.
    ///
    /// # Errors
    /// `ValueKeyUnusable` when the cipher refuses a key; `ValueSealFailed` when the blob is not a sealed value or its tag does not hold.
    pub(in crate::keys) fn open_with(&self, value: &ValueId, blob: &[u8], data: &[u8; 32]) -> Result<Zeroizing<Vec<u8>>, Refusal> {
        self.open_copy_with(value, 0, blob, data)
    }

    /// The plaintext of the `copy`th copy of `value` sealed as `blob` under `data`, with the copy's nonce as `Sealed::copy` took it.
    ///
    /// # Errors
    /// As `open_with`.
    fn open_copy_with(&self, value: &ValueId, copy: u64, blob: &[u8], data: &[u8; 32]) -> Result<Zeroizing<Vec<u8>>, Refusal> {
        let (magic, sealed) = blob.split_first().ok_or(Refusal::ValueSealFailed)?;
        if *magic != SEALED {
            return Err(Refusal::ValueSealFailed);
        }
        let value_nonce = self.copy_nonce(value, copy);
        let mut opened = Zeroizing::new(sealed.to_vec());
        Self::open_bytes(data, value_nonce, &mut opened)?;
        Ok(opened)
    }

    /// The plaintext of `value`, from the key the service holds in memory; `ValueErased` when it holds none. The bare bytes stay in
    /// this crate: a caller outside it is given an `Opened`, by `opened` or by the service.
    ///
    /// # Errors
    /// `ValueErased` when no key is held for the value; `WallKeyUnavailable` when the service's memory is poisoned; `ValueKeyUnusable`
    /// or `ValueSealFailed` as the blob fails to open.
    pub(crate) fn open(&self, value: &ValueId, blob: &[u8]) -> Result<Zeroizing<Vec<u8>>, Refusal> {
        let data = self.cached(value)?.ok_or(Refusal::ValueErased)?;
        self.open_with(value, blob, &data)
    }

    /// The `FactValue` of the `copy`th copy of `value` stored as `stored`, decoded as `fact_type`: the replay of a stored command
    /// reads back the plaintext a sealed command copy holds without sealing it again.
    ///
    /// # Errors
    /// `ValueErased` when the key service holds no key for `value`; `ValueSealFailed` when `stored` is no sealed value of the copy,
    /// its tag does not hold, or its plaintext is no value of `fact_type`; `WallKeyUnavailable` when the service's memory is poisoned.
    pub(crate) fn open_fact(&self, value: &ValueId, copy: u64, stored: &FactValue, fact_type: &FactType) -> Result<FactValue, Refusal> {
        let blob = stored.bytes_or(Refusal::ValueSealFailed)?;
        let data = self.cached(value)?.ok_or(Refusal::ValueErased)?;
        let plain = self.open_copy_with(value, copy, blob, &data)?;
        FactValue::decode(fact_type, plain.as_slice()).map_err(|_not_of_type| Refusal::ValueSealFailed)
    }

    /// The one opening path of a stored sealed value: `stored`, the value a fact row holds (the sealed bytes, never a plaintext),
    /// opened with the key of `value`, the identity it was sealed under. The value comes back as an `Opened`, a type of its own that
    /// no sealed bytes and no stored row can be made into except through this method; it is never stored: a rule judges it, or a
    /// granted read returns it, and it is wiped when dropped.
    ///
    /// # Errors
    /// `ValueSealFailed` when `stored` holds no bytes, is no sealed value or its tag does not hold; `ValueErased` when the key
    /// service holds no key for `value`; `WallKeyUnavailable` when its memory is poisoned; `ValueKeyUnusable` when the key is refused.
    pub fn opened(&self, value: &ValueId, stored: &FactValue) -> Result<Opened, Refusal> {
        let blob = stored.bytes_or(Refusal::ValueSealFailed)?;
        let plain = self.open(value, blob)?;
        Ok(Opened::of(value.clone(), plain))
    }
}
