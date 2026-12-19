//! Reads the kind version an act's action carries.

use crate::cause::Cause;
use crate::command::{Content, Declare};
use crate::kind_rules::carried::Carried;
use crate::memory::Memory;
use base::id::Uuid;

impl Content {
    /// The version the act's action carries, held to the wall's declarations in `memory` and the act's own (`Carried::read`),
    /// `None` when it carries none.
    pub(super) fn carried_in(&self, memory: &Memory) -> Result<Option<crate::kind_rules::carried::Carried>, Cause> {
        let own: Vec<Uuid> = self
            .declarations()
            .iter()
            .filter_map(|declaration| match declaration {
                Declare::Fact(fact) => Some(fact.attribute()),
                Declare::Measure(_measure) => None,
                Declare::Kind(_statement) => None,
            })
            .collect();
        let wall = memory.kinds().wall();
        Carried::read(self.action_facts(), &own, |attributes| memory.terms(wall, attributes, &[]))
    }
}
