//! What a version of a node states.

use super::checked::Checked;
use crate::refusal::Refusal;
use base::fact::{Fact, ordered};
use base::id::Uuid;
use record::fact::Stance;

/// A fact a version of a node asserts or takes back (founder-rulings.md#what-jowgik-is: "any change of that record is
/// append only."): a retraction is a row of its own, nothing is removed. `F` is the fact: the writer's checked fact for a
/// version it makes, the stored fact (`base::fact::Fact`) for a version read back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Statement<F> {
    pub(super) fact: F,
    pub(super) stance: Stance,
}

impl<F> Statement<F> {
    /// The fact is asserted from this version.
    #[must_use]
    pub fn assert(fact: F) -> Self {
        Self { fact, stance: Stance::Assert }
    }

    /// The fact is taken back by this version.
    #[must_use]
    pub fn retract(fact: F) -> Self {
        Self { fact, stance: Stance::Retract }
    }

    /// The fact.
    #[must_use]
    pub const fn fact(&self) -> &F {
        &self.fact
    }

    /// Whether it is asserted or taken back.
    #[must_use]
    pub fn stance(&self) -> Stance {
        self.stance.clone()
    }

    /// The statements in the one order the leaf and the store use (by attribute, `base::fact::ordered`), each attribute once:
    /// the one door for a version made (a checked fact) and a version read back (a stored fact), each naming its attribute.
    ///
    /// # Errors
    /// `FactAttributeRepeated` when an attribute is stated twice.
    pub(crate) fn in_order(facts: Vec<Self>, attribute: fn(&Self) -> Uuid) -> Result<Vec<Self>, Refusal> {
        Ok(ordered(facts, attribute)?)
    }
}

impl<F: Checked> Statement<F> {
    /// The fact as the store holds it.
    pub(crate) fn stored_fact(&self) -> Fact {
        Fact::of(self.fact.attribute(), self.fact.value().clone())
    }
}

impl Statement<Fact> {
    /// A statement read back from the store.
    pub(crate) const fn stored(fact: Fact, stance: Stance) -> Self {
        Self { fact, stance }
    }
}
