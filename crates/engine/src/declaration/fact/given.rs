//! The checked facts an atom is given: none, or at least one.

use super::checked::CheckedFact;
use base::fact::{Fact, Facts};

/// The facts a trigger, an action or a transaction is given, each checked: either it is given none, by its own case, or it is
/// given at least one. A caller makes `These` only by naming a first fact (`with` adds the rest), so no empty list stands
/// for "none" or for "this refused part states none".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckedFacts {
    /// No fact is given.
    None,
    /// These facts are given: the first, then the rest.
    These(CheckedFact, Vec<CheckedFact>),
}

impl CheckedFacts {
    /// These facts and one more.
    #[must_use]
    pub fn with(self, fact: CheckedFact) -> Self {
        match self {
            Self::None => Self::These(fact, Vec::new()),
            Self::These(first, mut rest) => {
                rest.push(fact);
                Self::These(first, rest)
            }
        }
    }

}

impl From<CheckedFacts> for Facts {
    fn from(checked: CheckedFacts) -> Self {
        match checked {
            CheckedFacts::None => Self::None,
            CheckedFacts::These(first, rest) => Self::These(first.into(), rest.into_iter().map(Fact::from).collect()),
        }
    }
}
