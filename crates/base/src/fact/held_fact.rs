//! What a fact an atom holds is.

use super::fact_type::FactType;
use super::value::FactValue;
use crate::id::Uuid;
use crate::refusal::Refusal;

/// A fact an atom holds: an attribute and a value. The one definition of a held fact: the trigger, the action, the
/// transaction and the node each keep only their own table of these. The engine's wall writer makes one only of a fact it
/// checked against the wall's declaration (design.md section 6, step 5), or reads it back from a row.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Fact {
    pub(super) attribute: Uuid,
    value: FactValue,
}

impl Fact {
    /// The fact of `attribute` holding `value`.
    #[must_use]
    pub const fn of(attribute: Uuid, value: FactValue) -> Self {
        Self { attribute, value }
    }

    /// A stored fact: its attribute, its fact type and its bytes.
    ///
    /// # Errors
    /// The refusal of `FactValue::decode` when the bytes are not a value of the type.
    pub fn stored(attribute: Uuid, fact_type: FactType, bytes: &[u8]) -> Result<Self, Refusal> {
        Ok(Self { attribute, value: FactValue::decode(fact_type, bytes)? })
    }

    /// The attribute.
    #[must_use]
    pub const fn attribute(&self) -> Uuid {
        self.attribute
    }

    /// The value.
    #[must_use]
    pub const fn value(&self) -> &FactValue {
        &self.value
    }

    /// The value's fact type, as the store and the leaf take it.
    #[must_use]
    pub const fn fact_type(&self) -> FactType {
        self.value.fact_type()
    }

    /// The value's bytes, as the store and the leaf take them.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        self.value.encode()
    }
}
