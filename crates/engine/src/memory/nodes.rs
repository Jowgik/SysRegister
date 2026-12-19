//! Gives the plan the rows of the nodes a command changes.

use super::whole::Memory;
use base::id::Uuid;
use base::mark::Read;
use std::collections::BTreeSet;

/// The rows memory holds of the nodes a command changes the facts of (`Memory::node_rows_of`), held to no chain yet.
#[derive(Debug)]
pub struct NodesAsked {
    /// Each node's own row.
    pub(crate) headers: Vec<node::Header<Read>>,
    /// Which of the nodes are acts' nodes.
    pub(crate) acts: BTreeSet<Uuid>,
    /// The nodes' stored versions.
    pub(crate) versions: Vec<node::VersionRow<Read>>,
    /// The fact rows of those versions.
    pub(crate) facts: Vec<node::FactRow<Read>>,
}

impl Memory {
    /// What memory holds of the structural nodes `ids` a command changes the facts of: each node's row, which of them are acts'
    /// nodes, and their versions with their fact rows, which the plan holds to each node's chain.
    #[must_use]
    pub(crate) fn node_rows_of(&self, ids: &[Uuid]) -> NodesAsked {
        let mut headers = Vec::new();
        let mut versions = Vec::new();
        let mut facts = Vec::new();
        for id in ids {
            if let Some(header) = self.node_headers.get(id) {
                headers.push(header.clone());
            }
            if let Some(rows) = self.node_rows.get(id) {
                versions.extend(rows.versions.iter().cloned());
                facts.extend(rows.facts.iter().cloned());
            }
        }
        let acts = ids.iter().filter(|id| self.act_nodes.contains(*id)).copied().collect();
        NodesAsked { headers, acts, versions, facts }
    }
}
