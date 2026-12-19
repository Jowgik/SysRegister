//! A fact checked against its declaration.

use base::fact::{Fact, FactValue};
use base::id::Uuid;
use node::fact::Checked;

/// A fact checked against its declaration: made only by `FactDeclaration::check`, its fields private, so no caller makes one
/// without the check. It is the checked fact the wall writer instantiates the node atom with (founder-rulings.md, Decided
/// 2026-11-15d, (6): "the node atom's types are generic over the checked fact, which only the writer's declaration check
/// makes"): the node reads it through `node::fact::Checked`, whose methods only read.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CheckedFact {
    pub(super) attribute: Uuid,
    pub(super) value: FactValue,
}

impl CheckedFact {
    /// An already-sealed personal value, its bytes ciphertext under its own key: the engine's write path makes it from a
    /// `keys::Sealed`, so no plaintext stands as a checked fact (design.md section 10).
    #[must_use]
    pub(crate) const fn sealed(attribute: Uuid, value: FactValue) -> Self {
        Self { attribute, value }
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
}

impl Checked for CheckedFact {
    fn attribute(&self) -> Uuid {
        self.attribute
    }

    fn value(&self) -> &FactValue {
        &self.value
    }
}

impl From<CheckedFact> for Fact {
    fn from(checked: CheckedFact) -> Self {
        Self::of(checked.attribute, checked.value)
    }
}
