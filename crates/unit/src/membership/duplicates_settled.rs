//! Nodes judged by the duplicate rule a membership kind declares.

use crate::membership::duplicates::Duplicates;
use crate::membership::kind::Membership;
use crate::membership::node::Node;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

impl Membership {
    /// No two of `nodes` hold exactly the same members: each member set a key of one set.
    fn nodes_distinct(nodes: impl Iterator<Item = BTreeSet<Uuid>>) -> Result<(), Refusal> {
        let mut seen: BTreeSet<BTreeSet<Uuid>> = BTreeSet::new();
        for members in nodes.filter(|members| !members.is_empty()) {
            if !seen.insert(members) {
                return Err(Refusal::NodeDuplicated);
            }
        }
        Ok(())
    }

    /// The node distinctness the kind declares over `nodes`: `Duplicates::Refused` refuses two nodes with one member set.
    pub(super) fn duplicates_settled<'a>(&self, nodes: impl Iterator<Item = &'a Node>) -> Result<(), Refusal> {
        self.duplicates_held(nodes.map(|node| node.members.keys().copied().collect()))
    }

    /// The node distinctness the kind declares over nodes given by the ids of their members alone.
    pub(super) fn duplicates_held(&self, nodes: impl Iterator<Item = BTreeSet<Uuid>>) -> Result<(), Refusal> {
        match self.duplicates {
            Duplicates::Allowed => Ok(()),
            Duplicates::Refused => Self::nodes_distinct(nodes),
        }
    }

    /// `after`, the node `node` as an act leaves it, holds the members of no other node of `held` (`nodes_distinct`).
    pub(super) fn unlike_others(&self, held: &BTreeMap<Uuid, Node>, node: Uuid, after: &Node) -> Result<(), Refusal> {
        self.duplicates_settled(Self::laid(held, node, after))
    }
}
