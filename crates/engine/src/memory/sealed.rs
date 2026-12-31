//! Names the identity a stored fact is sealed under.

use super::whole::Memory;
use crate::keys::ValueId;
use base::fact::FactValue;
use base::id::Uuid;
use record::fact::Stance;

impl Memory {
    /// The current assertion of `attribute` of `holder`, a unit or a node of `wall`, as stored, with the identity a sensitive value of
    /// it is sealed under: the row's own transaction, which `Plan::sealed_fact` and `Plan::sealed_node_fact` sealed it under. The one
    /// place the sealed identity of a stored fact is read, for the judge and for a granted read (`opening`).
    #[must_use]
    pub(crate) fn sealed_as(&self, wall: Uuid, holder: Uuid, attribute: Uuid) -> Option<SealedAs<'_>> {
        if let Some(row) = self.last_fact(holder, attribute) {
            return Some(SealedAs { stance: row.stance(), stored: row.value(), identity: ValueId::fact(wall, row.tx(), holder, attribute) });
        }
        let last = self.node_rows.get(&holder).and_then(|rows| rows.last.get(&attribute))?;
        Some(SealedAs { stance: last.stance(), stored: last.fact().value(), identity: ValueId::node(wall, last.tx(), holder, attribute) })
    }
}

/// The current assertion of an attribute as it is stored (`Memory::sealed_as`).
#[derive(Debug)]
pub struct SealedAs<'m> {
    /// Whether it asserts or retracts.
    pub(crate) stance: Stance,
    /// The value as stored: a sensitive one is its sealed bytes.
    pub(crate) stored: &'m FactValue,
    /// The identity a sensitive value of it is sealed under.
    pub(crate) identity: ValueId,
}
