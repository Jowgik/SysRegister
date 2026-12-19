//! The facts a part of an act states, taken out of it one by one.

use crate::command::act_fact::{ActFact, ActFacts};

impl ActFacts {
    /// The facts stated, none for an act that states none.
    pub(super) fn into_acts(self) -> Vec<ActFact> {
        match self {
            Self::Unstated => Vec::new(),
            Self::Stated(listed) => listed.into_acts(),
        }
    }
}

impl crate::command::Listed {
    /// The facts, in the order stated.
    fn into_acts(self) -> Vec<ActFact> {
        std::iter::once(self.first).chain(self.rest).collect()
    }
}
