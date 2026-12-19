//! The held nodes as an act leaves them.

use crate::membership::kind::Membership;
use crate::membership::node::Node;
use base::id::Uuid;
use std::collections::BTreeMap;

impl Membership {
    /// The nodes of `held` that hold `member`, each as `changed` has it when it has it.
    pub(super) fn containing<'a>(held: &'a BTreeMap<Uuid, Node>, changed: &'a BTreeMap<Uuid, Node>, member: Uuid) -> Vec<&'a Node> {
        held.iter().map(|(id, node)| match changed.get(id) {
            Some(swapped) => swapped,
            None => node,
        }).filter(|node| node.members.contains_key(&member)).collect()
    }

    /// The nodes of `held` with `node` as an act leaves it (`after`): what the distinct checks read after the act.
    pub(super) fn laid<'a>(held: &'a BTreeMap<Uuid, Node>, node: Uuid, after: &'a Node) -> impl Iterator<Item = &'a Node> {
        held.iter().map(move |(id, held_node)| if *id == node { after } else { held_node })
    }
}
