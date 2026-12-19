//! Gives a sealed value as the value a fact stores.

use crate::keys::sealed::Sealed;
use crate::refusal::Refusal;
use base::fact::FactValue;

impl Sealed {
    /// The sealed bytes as the value a fact stores: a bytes value, never the plaintext.
    ///
    /// # Errors
    /// `BlobTooLong` when the ciphertext is longer than a facts value holds.
    pub fn fact_value(&self) -> Result<FactValue, Refusal> {
        Ok(FactValue::bytes(self.bytes.as_slice())?)
    }
}
