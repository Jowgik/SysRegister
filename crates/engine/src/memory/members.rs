//! Finds what stands for a membership request.

use super::whole::Memory;
use base::id::Uuid;
use node::link::Found;
use node::member::Member;
use std::collections::BTreeSet;

impl Memory {
    /// What stands for an act's membership request (`Asked::admit` decides), from memory: the nodes it names that the wall
    /// holds, the acts' nodes among them, and the members it names that are atoms of the wall, the units the act itself
    /// starts (`starting`) and the units under the ids of the nodes it begins included.
    #[must_use]
    pub(crate) fn found(&self, asked: &node::link::Asked, starting: &[Uuid]) -> Found {
        let named = asked.nodes();
        let nodes = named.iter().filter(|id| self.node_headers.contains_key(*id)).copied().collect();
        let acts = named.iter().filter(|id| self.act_nodes.contains(*id)).copied().collect();
        let mut found: BTreeSet<Member> = starting.iter().map(|unit| Member::Record(*unit)).collect();
        found.extend(asked.new_ids().into_iter().filter(|id| self.starts.contains_key(id)).map(Member::Record));
        for member in asked.members() {
            let held = match member {
                Member::Record(unit) => self.starts.contains_key(&unit),
                Member::Node(node) => self.node_headers.contains_key(&node),
                Member::Trigger(_) | Member::Action(_) | Member::Transaction(_) => self.atoms.contains(&member),
            };
            if held {
                let _new = found.insert(member);
            }
        }
        Found::of(nodes, found, acts)
    }
}
