//! Held numbers judged by the count rules of a membership kind.

use crate::membership::count::Count;
use crate::membership::judged::Judged;
use crate::membership::kind::Membership;
use crate::membership::node::Node;
use crate::refusal::Refusal;

impl Membership {
    fn pair(&self, node_state: &str, member_state: &str) -> Result<(Count, Count), Refusal> {
        self.rule(node_state, member_state).ok_or(Refusal::StateUnknown)
    }

    /// `node` holds, for each member state, a number of such members its state's rule allows.
    pub(super) fn node_holds(&self, node: &Node, judged: Judged) -> Result<(), Refusal> {
        if !self.node_states.contains(&node.state) {
            return Err(Refusal::StateUnknown);
        }
        if !node.members.values().all(|state| self.member_states.contains(state)) {
            return Err(Refusal::StateUnknown);
        }
        for member_state in &self.member_states {
            let (per_node, _per_member) = self.pair(&node.state, member_state)?;
            let held = node.members.values().filter(|state| *state == member_state).count();
            if !judged.holds(&per_node, held) {
                return Err(Refusal::NodeSizeWrong);
            }
        }
        Ok(())
    }

    /// `member`, in `member_state`, is in, for each node state, a number of such nodes its rule allows. `nodes` are the nodes
    /// it is in.
    pub(super) fn member_in(&self, member_state: &str, nodes: &[&Node], judged: Judged) -> Result<(), Refusal> {
        for node_state in &self.node_states {
            let (_per_node, per_member) = self.pair(node_state, member_state)?;
            let held = nodes.iter().filter(|node| node.state == *node_state).count();
            if !judged.holds(&per_member, held) {
                return Err(Refusal::MemberDegreeWrong);
            }
        }
        Ok(())
    }
}
