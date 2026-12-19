//! The keeping of a written plan in memory.

use crate::memory::Memory;
use crate::plan::whole::Plan;
use base::id::Uuid;

impl Plan {
    /// Keeps in `memory` what the plan wrote, once its act is written.
    pub(crate) fn kept_in(&self, memory: &mut Memory, agent: Uuid) {
        memory.keep_owner(agent, &self.starts);
        memory.keep_rows(&self.starts, &self.facts, &self.holdings, &self.held);
        memory.keep_keys(self.keyed.kept());
        memory.keep_declarations(&self.declared);
    }
}
