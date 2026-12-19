//! Names the identity a stored fact is sealed under.

use super::whole::Memory;
use base::id::Uuid;
use record::fact::Stance;

impl Memory {
    /// The current assertion of `attribute` of `holder`, a unit or a node of `wall`, as stored, with the identity a sensitive value of
    /// it is sealed under: the row's own transaction, which `Plan::sealed_fact` and `Plan::sealed_node_fact` sealed it under. The one
    /// place the sealed identity of a stored fact is read, for the judge and for a granted read (`opening`).
    #[must_use]
    pub(crate) fn sealed_as(&self, wall: Uuid, holder: Uuid, attribute: Uuid) -> Option<(Stance, &base::fact::FactValue, crate::keys::ValueId)> {
        if let Some(row) = self.last_fact(holder, attribute) {
            return Some((row.stance(), row.value(), crate::keys::ValueId::fact(wall, row.tx(), holder, attribute)));
        }
        let last = self.node_rows.get(&holder).and_then(|rows| rows.last.get(&attribute))?;
        Some((last.stance(), last.fact().value(), crate::keys::ValueId::node(wall, last.tx(), holder, attribute)))
    }
}
