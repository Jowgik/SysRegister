//! Makes the read grants an agent holds.

use super::whole::Memory;
use action::operation::Operation;
use base::id::Uuid;

impl Memory {
    /// The read grants `agent` holds: each grant node of `Read` it is a current member of, its coverage read from the scope the
    /// founding act or the creating act stored. A grant within no clause (an open scope) opens every attribute the wall declares,
    /// at the whole wall: the founding act's first agent's root read. A grant within clauses opens the attributes its `Fields`
    /// clauses name, on the units the agent owns or holds authority over (`Reach::Units`).
    #[must_use]
    pub fn read_grants_of(&self, agent: Uuid) -> Vec<crate::grant::ReadGrant> {
        let declared = self.kinds.declared_attributes();
        self.held_by(agent)
            .into_values()
            .filter(|row| row.operation() == Operation::Read)
            .map(|row| crate::grant::ReadGrant::scoped(row.node(), row.scope(), &declared))
            .collect()
    }
}
