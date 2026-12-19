//! The stored versions of one node.

use base::id::Uuid;
use base::mark::Read;
use std::collections::BTreeMap;

/// The stored versions of one node with the fact rows of each: what the plan makes its chain again from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeRows {
    pub(super) versions: Vec<node::VersionRow<Read>>,
    pub(super) facts: Vec<node::FactRow<Read>>,
    /// The fact row of the latest version that states each attribute, by attribute: the node's current statement of it, read by
    /// one get. Kept by `add_fact`, the one door a fact row comes in by.
    pub(super) last: BTreeMap<Uuid, node::FactRow<Read>>,
}

impl NodeRows {
    /// No row yet.
    pub(super) const fn none() -> Self {
        Self { versions: Vec::new(), facts: Vec::new(), last: BTreeMap::new() }
    }

    /// `row` held, and the node's last statement of its attribute when its version is after the one held.
    pub(super) fn add_fact(&mut self, row: node::FactRow<Read>) {
        match self.last.entry(row.fact().attribute()) {
            std::collections::btree_map::Entry::Occupied(mut held) => {
                if held.get().version() < row.version() {
                    let _earlier = held.insert(row.clone());
                }
            }
            std::collections::btree_map::Entry::Vacant(first) => {
                let _new = first.insert(row.clone());
            }
        }
        self.facts.push(row);
    }
}
