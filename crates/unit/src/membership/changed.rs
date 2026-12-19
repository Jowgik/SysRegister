//! One act's change to the held nodes judged by a membership kind.

use crate::membership::judged::Judged;
use crate::membership::kind::Membership;
use crate::membership::node::Node;
use crate::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeMap;

impl Membership {
    /// One act joins `member`, in `member_state`, to `node`. Judged by the upper bounds of the node's and the member's
    /// rules (the node and the member only grow), and by pair uniqueness when declared: a pair repeated by this join always
    /// has `member` in it.
    ///
    /// # Errors
    /// `NodeUnknown` for a node not held, `MemberRepeated` for a member already in it, `StateUnknown`, `NodeSizeWrong`,
    /// `MemberDegreeWrong`, `PairRepeated` for a kind with pair uniqueness when `member` is already with one of the node's
    /// members in another node, or `NodeDuplicated` for a kind refusing duplicate nodes when the node then holds the members of
    /// another.
    pub fn joined(&self, held: &BTreeMap<Uuid, Node>, node: Uuid, member: Uuid, member_state: &str) -> Result<(), Refusal> {
        let before = held.get(&node).ok_or(Refusal::NodeUnknown)?;
        if before.members.contains_key(&member) {
            return Err(Refusal::MemberRepeated);
        }
        let after = before.clone().with(member, member_state);
        self.node_holds(&after, Judged::Growing)?;
        self.unlike_others(held, node, &after)?;
        let changed = BTreeMap::from([(node, after.clone())]);
        self.member_in(member_state, &Self::containing(held, &changed, member), Judged::Growing)?;
        self.pairs_settled(Self::laid(held, node, &after))
    }

    /// One act takes `member` out of `node`. The node and the member settle: judged by both bounds.
    ///
    /// # Errors
    /// `NodeUnknown`, `MemberAbsent` for a member not in the node, `NodeSizeWrong`, `MemberDegreeWrong`, or `NodeDuplicated`.
    pub fn left(&self, held: &BTreeMap<Uuid, Node>, node: Uuid, member: Uuid) -> Result<(), Refusal> {
        let before = held.get(&node).ok_or(Refusal::NodeUnknown)?;
        let state = before.members.get(&member).ok_or(Refusal::MemberAbsent)?.clone();
        let mut after = before.clone();
        let _gone = after.members.remove(&member);
        self.node_holds(&after, Judged::Settled)?;
        self.unlike_others(held, node, &after)?;
        let changed = BTreeMap::from([(node, after)]);
        self.member_in(&state, &Self::containing(held, &changed, member), Judged::Settled)
    }

    /// One act moves `node` to `state`. The node, and each of its members in their nodes, settle in the new state.
    ///
    /// # Errors
    /// `NodeUnknown`, `StateUnknown`, `NodeSizeWrong` or `MemberDegreeWrong`.
    pub fn node_moved(&self, held: &BTreeMap<Uuid, Node>, node: Uuid, state: &str) -> Result<(), Refusal> {
        let mut after = held.get(&node).ok_or(Refusal::NodeUnknown)?.clone();
        state.clone_into(&mut after.state);
        self.node_holds(&after, Judged::Settled)?;
        let changed = BTreeMap::from([(node, after.clone())]);
        for (member, member_state) in &after.members {
            self.member_in(member_state, &Self::containing(held, &changed, *member), Judged::Settled)?;
        }
        Ok(())
    }

    /// One act moves `member` to `state`, in every node that holds it. Each of those nodes, and the member, settle with it.
    ///
    /// # Errors
    /// `StateUnknown`, `NodeSizeWrong` or `MemberDegreeWrong`.
    pub fn member_moved(&self, held: &BTreeMap<Uuid, Node>, member: Uuid, state: &str) -> Result<(), Refusal> {
        let mut changed: BTreeMap<Uuid, Node> = BTreeMap::new();
        for (id, node) in held.iter().filter(|(_id, node)| node.members.contains_key(&member)) {
            let mut after = node.clone();
            let _was = after.members.insert(member, state.to_owned());
            self.node_holds(&after, Judged::Settled)?;
            let _none_before = changed.insert(*id, after);
        }
        self.member_in(state, &Self::containing(held, &changed, member), Judged::Settled)
    }
}
