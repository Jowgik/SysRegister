//! How many of a start's facts count toward the act's ceiling.

use crate::command::starting::Starting;

impl Starting {
    /// How many of the start's facts count toward the act's facts (design.md section 6): the state belongs to the start, so one
    /// fact of the state attribute counts with the start; every other fact, and a state fact stated again, counts as a fact.
    pub(crate) fn counted_facts(&self) -> usize {
        // The first fact of the state attribute is left out of the count and nothing is taken from a count, so none falls below zero.
        let mut state_met = false;
        self.facts
            .iter()
            .filter(|fact| {
                let first_state = !state_met && self.state == fact.attribute;
                state_met |= first_state;
                !first_state
            })
            .count()
    }
}
