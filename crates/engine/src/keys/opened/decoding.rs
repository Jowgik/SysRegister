//! Decodes an opened value as the type its attribute is declared with.

use crate::keys::opened::Opened;
use crate::refusal::Refusal;
use base::fact::{FactType, FactValue};

impl Opened {
    /// The value as `fact_type`, the type its attribute is declared with: what a seal made of its encoding.
    ///
    /// # Errors
    /// `ValueSealFailed` when the plaintext is no value of `fact_type`.
    pub fn fact(&self, fact_type: &FactType) -> Result<FactValue, Refusal> {
        FactValue::decode(fact_type, self.plain()).map_err(|_not_of_type| Refusal::ValueSealFailed)
    }
}
