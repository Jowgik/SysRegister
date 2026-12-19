//! The facts an atom is given.

use super::held_fact::Fact;

/// The facts a trigger, an action or a transaction is given: either it is given none, by its own case, or it is given at
/// least one. A caller makes `These` only by naming a first fact (`with` adds the rest), so no empty list stands for "none"
/// or for "this refused part states none".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Facts {
    /// No fact is given.
    None,
    /// These facts are given: the first, then the rest.
    These(Fact, Vec<Fact>),
}

impl Facts {
    /// These facts and one more.
    #[must_use]
    pub fn with(self, fact: Fact) -> Self {
        match self {
            Self::None => Self::These(fact, Vec::new()),
            Self::These(first, mut rest) => {
                rest.push(fact);
                Self::These(first, rest)
            }
        }
    }
}
