//! Held numbers judged by the count rules of a membership kind.

use crate::membership::count::Count;
use crate::membership::judged::Judged;
use crate::membership::kind::Membership;
use crate::membership::node::Node;
use crate::refusal::Refusal;
use operators::rule::Headcount;

impl Membership {
    fn pair(&self, node_state: &str, member_state: &str) -> Result<(Count, Count), Refusal> {
        self.rule(node_state, member_state).ok_or(Refusal::StateUnknown)
    }

    /// `node` holds, for each member state, a number of such members its state's rule allows.
    pub(super) fn node_holds(&self, node: &Node, judged: &Judged) -> Result<(), Refusal> {
        self.size_holds(&node.state, &node.heads()?, judged)
    }

    /// A node in `node_state` whose members are `heads` holds, for each member state, a number of such members its state's rule
    /// allows: the one judge of a node's size, by the count of its members alone (ADR 0020, decision 5).
    pub(super) fn size_holds(&self, node_state: &str, heads: &Headcount, judged: &Judged) -> Result<(), Refusal> {
        if !self.node_states.contains(node_state) {
            return Err(Refusal::StateUnknown);
        }
        if !heads.each().all(|(_kind, state, _count)| self.member_states.contains(state)) {
            return Err(Refusal::StateUnknown);
        }
        for member_state in &self.member_states {
            let (per_node, _per_member) = self.pair(node_state, member_state)?;
            if !judged.holds(&per_node, heads.in_state(member_state)?) {
                return Err(Refusal::NodeSizeWrong);
            }
        }
        Ok(())
    }

    /// `member`, in `member_state`, is in, for each node state, a number of such nodes its rule allows. `nodes` are the nodes
    /// it is in.
    pub(super) fn member_in(&self, member_state: &str, nodes: &[&Node], judged: &Judged) -> Result<(), Refusal> {
        self.degree_holds(member_state, |node_state| Ok(nodes.iter().filter(|node| node.state == node_state).count()), judged)
    }

    /// A member in `member_state` is in, for each node state, a number of such nodes its rule allows, `held` giving how many nodes of
    /// a state it is in: the one judge of a member's count of nodes.
    pub(super) fn degree_holds(&self, member_state: &str, held: impl Fn(&str) -> Result<usize, Refusal>, judged: &Judged) -> Result<(), Refusal> {
        for node_state in &self.node_states {
            let (_per_node, per_member) = self.pair(node_state, member_state)?;
            if !judged.holds(&per_member, held(node_state)?) {
                return Err(Refusal::MemberDegreeWrong);
            }
        }
        Ok(())
    }
}
