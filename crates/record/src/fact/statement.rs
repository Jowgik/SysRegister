//! What a transaction states about one attribute.

use super::stance::Stance;
use crate::refusal::Refusal;
use base::fact::{Fact, FactValue};
use base::id::Uuid;

/// What a transaction states or takes back about one attribute, before any unit, transaction or line is named: the
/// parsed ask. It is not a stored fact; the rows are made from it by the start or the changes of the unit it is about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Statement {
    pub(super) attribute: Uuid,
    pub(super) value: FactValue,
    pub(super) stance: Stance,
}

impl Statement {
    /// A statement of `value` for `attribute`, asserted or taken back: made only by `of`.
    const fn new(attribute: Uuid, value: FactValue, stance: Stance) -> Self {
        Self { attribute, value, stance }
    }

    /// The fact, asserted or taken back as `stance` says: the one body of `assert` and `retract` (audit A9), so a caller holding a
    /// stance passes it and matches on none. The engine's wall writer makes a statement only of a fact it checked against the
    /// wall's declaration (design.md section 6, step 5).
    #[must_use]
    pub fn of(stance: Stance, fact: Fact) -> Self {
        Self::new(fact.attribute(), fact.value().clone(), stance)
    }

    /// The fact is asserted: `of(Stance::Assert, fact)`.
    #[must_use]
    pub fn assert(fact: Fact) -> Self {
        Self::of(Stance::Assert, fact)
    }

    /// The fact is taken back: `of(Stance::Retract, fact)`.
    #[must_use]
    pub fn retract(fact: Fact) -> Self {
        Self::of(Stance::Retract, fact)
    }

    /// The statements in the one order the leaf and the store use, by attribute, each attribute once: the one ordering of an
    /// atom's facts (`base::fact::ordered`), so an attribute is never stated twice in a start or a change.
    ///
    /// # Errors
    /// `FactAttributeRepeated` when an attribute is stated twice.
    pub(crate) fn in_order(facts: &[Statement]) -> Result<Vec<Statement>, Refusal> {
        Ok(base::fact::ordered(facts.to_vec(), Self::attribute)?)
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

    /// Whether the statement asserts or takes back.
    #[must_use]
    pub fn stance(&self) -> Stance {
        self.stance.clone()
    }
}
