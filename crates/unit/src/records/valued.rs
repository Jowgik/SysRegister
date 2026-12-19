//! The value an entity declares its units may hold.

use crate::refusal::Refusal;
use base::id::Uuid;
use record::value::Sides;
use std::collections::BTreeSet;

/// Whether an entity declares value: not at all, or its measures with the two sides it declares, stated together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Valued {
    /// The entity declares no value: its units hold none, so they may neither owe nor hold.
    Undeclared,
    /// The measures its units may hold value in and the two sides they declare at their start.
    Declared {
        /// The measures, none until each is named.
        measures: BTreeSet<Uuid>,
        /// The two sides.
        sides: Sides,
    },
}

// An entity's value's number in its bytes, given once and never moved.
base::numbered!(data Valued, number, ValuedCase, Refusal::BodyMalformed, Valued::Undeclared = 1 as Undeclared, Valued::Declared { .. } = 2 as Declared);

impl Valued {
    /// The two sides a unit declares at its start: its kind's, or both refused where the kind declares no value, as a unit that
    /// holds no value may neither owe nor hold. The one statement of that rule.
    #[must_use]
    pub fn sides(&self) -> Sides {
        match self {
            Self::Declared { sides, .. } => sides.clone(),
            Self::Undeclared => Sides::closed(),
        }
    }
}
