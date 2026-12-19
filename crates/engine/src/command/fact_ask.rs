//! A fact a command states of a unit or a node.

use base::fact::FactValue;
use base::id::Uuid;
use record::fact::Stance;

/// What a fact states about a unit: an attribute, its value and whether it is asserted or taken back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactAsk {
    pub(super) attribute: Uuid,
    pub(super) value: FactValue,
    pub(super) stance: Stance,
}

impl FactAsk {
    /// A fact asked.
    #[must_use]
    pub const fn new(attribute: Uuid, value: FactValue, stance: Stance) -> Self {
        Self { attribute, value, stance }
    }

    /// The attribute the fact names.
    pub(crate) const fn attribute(&self) -> Uuid {
        self.attribute
    }

    /// The value it states.
    pub(crate) const fn value(&self) -> &FactValue {
        &self.value
    }

    /// Whether it is asserted or taken back.
    pub(crate) fn stance(&self) -> Stance {
        self.stance.clone()
    }
}
