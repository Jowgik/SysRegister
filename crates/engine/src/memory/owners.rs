//! Says who owns a unit of the wall.

use super::whole::Memory;
use base::id::Uuid;

/// Who owns a unit or a node (`Memory::owner`): the agent of the act that began it, or none, for an id the wall holds no unit or
/// node under (one the act itself begins).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Owner {
    /// This agent owns it.
    Agent(Uuid),
    /// The wall holds no unit or node under the id.
    Unheld,
}

impl Memory {
    /// The agent that owns the unit or the node `id`: the agent of the trigger of the act that began it. None for an id the
    /// wall holds no unit or node under.
    #[must_use]
    pub fn owner(&self, id: Uuid) -> Owner {
        match self.owners.get(&id) {
            Some(agent) => Owner::Agent(*agent),
            None => Owner::Unheld,
        }
    }
}
