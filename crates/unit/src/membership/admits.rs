//! The whole held design judged by a membership kind.

use crate::membership::judged::Judged;
use crate::membership::kind::Membership;
use crate::membership::node::Node;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeMap;

impl Membership {
    /// The members held settle under every rule: every node holds the members its state's rules allow, and every member is in
    /// the nodes its state's rules allow; and a kind with pair uniqueness has no pair in two nodes. `held` maps each node to
    /// what it holds now.
    ///
    /// # Errors
    /// `StateUnknown`, `NodeSizeWrong`, `MemberDegreeWrong`, or `PairRepeated`.
    pub fn admits(&self, held: &BTreeMap<Uuid, Node>) -> Result<(), Refusal> {
        let nothing = BTreeMap::new();
        let mut members: BTreeMap<Uuid, &str> = BTreeMap::new();
        for node in held.values() {
            self.node_holds(node, Judged::Settled)?;
            for (member, state) in &node.members {
                let _before = members.insert(*member, state);
            }
        }
        for (member, state) in members {
            self.member_in(state, &Self::containing(held, &nothing, member), Judged::Settled)?;
        }
        self.pairs_settled(held.values())?;
        self.duplicates_settled(held.values())
    }
}
