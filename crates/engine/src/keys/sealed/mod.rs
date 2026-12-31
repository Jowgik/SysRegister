//! Is a personal value sealed, a type no plaintext can stand for.

mod stored;

use crate::keys::identity::ValueId;
use crate::keys::wrap_key::WrapKey;
use crate::refusal::Refusal;
use base::fact::FactValue;
use zeroize::Zeroizing;

/// A personal value sealed under its own data key: made only by `of` and `copy`, so a plaintext value can never stand where a sealed one is
/// required (core-rules.md bar 11: the compiler refuses the shape, not a runtime check). Its bytes are the value's ciphertext and
/// tag only; the data key is the key service's own row, never beside the value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sealed {
    value: ValueId,
    bytes: Vec<u8>,
}

impl Sealed {
    /// `plain`, the value `value`'s plaintext, sealed under its own key.
    ///
    /// # Errors
    /// As `WrapKey::seal`.
    pub fn of(wrap: &WrapKey, value: &ValueId, plain: &FactValue) -> Result<Self, Refusal> {
        Self::copy(wrap, value, 0, plain)
    }

    /// `plain`, the value `value`'s plaintext, sealed as the `copy`th copy one stored command holds of it, under the value's own key:
    /// the first copy is the bytes `of` gives, the fact row's own (`WrapKey::seal_copy`).
    ///
    /// # Errors
    /// As `WrapKey::seal`.
    pub fn copy(wrap: &WrapKey, value: &ValueId, copy: u64, plain: &FactValue) -> Result<Self, Refusal> {
        let plain = Zeroizing::new(plain.encode());
        let bytes = wrap.seal_copy(value, copy, plain.as_slice())?;
        Ok(Self { value: value.clone(), bytes })
    }

    /// The value these bytes were sealed for: the only value whose key opens them.
    #[must_use]
    pub fn value(&self) -> &ValueId {
        &self.value
    }

    /// The sealed bytes, as the value's row holds them.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }
}
