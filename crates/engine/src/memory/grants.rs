//! The grants the wall holds.

use super::whole::Memory;
use base::id::Uuid;
use base::mark::Read;
use node::member::Member;
use node::roster::Joined;
use std::collections::BTreeMap;

impl Memory {
    /// The grant nodes `agent` is a current member of, in the order of their nodes: each borrowed from memory, never cloned,
    /// as the writer holds it for the whole turn.
    #[must_use]
    pub fn held_by(&self, agent: Uuid) -> BTreeMap<Uuid, &crate::grant::Row<Read>> {
        match self.roster.nodes_of(&Member::Record(agent)) {
            Joined::Ever(nodes) => nodes.iter().filter_map(|node| self.grants.get(node).map(|row| (*node, row))).collect(),
            Joined::Never => BTreeMap::new(),
        }
    }

    /// Whether the wall holds any grant node.
    #[must_use]
    pub fn founded(&self) -> crate::grant::GrantNodes {
        if self.grants.is_empty() { crate::grant::GrantNodes::Absent } else { crate::grant::GrantNodes::Present }
    }

    /// The row of a grant node the wall holds: the operation it grants and its scope.
    #[must_use]
    pub fn grants(&self, node: Uuid) -> Option<&crate::grant::Row<Read>> {
        self.grants.get(&node)
    }
}
