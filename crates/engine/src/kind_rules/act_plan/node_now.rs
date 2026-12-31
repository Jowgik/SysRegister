//! Gives a node as it stands now, as its kind judges it.

use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::pinning::Pinning;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::kinds::WallKinds;
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use std::collections::BTreeSet;
use unit::membership::{Membership, Node};

impl ActPlan {
    /// The node `node`, of the kind `kind`, as it stands now: its state, stated under the attribute the kind names, and its members
    /// `members`, each with its kind, in the state its own kind names, and a member that is a node with the members it holds now.
    ///
    /// # Errors
    /// `NodeStateUnreadable` for a node or a member whose state cannot be read.
    pub(crate) fn node_now(standing: &impl Standing, kinds: &WallKinds, kind: &Membership, node: Uuid, members: &BTreeSet<Uuid>) -> Result<Node, Rule> {
        let mut judged = Node::in_state(Self::state_now(standing, node, kind.state())?.as_str());
        for member in members {
            let pin = match standing.pin_of(*member) {
                Pinning::Under(pin) => pin,
                Pinning::GrantNode | Pinning::UnknownUnit => return Err(Rule::NodeStateUnreadable),
            };
            let member_attribute = Self::state_attribute(kinds, &pin)?;
            let state = Self::state_now(standing, *member, member_attribute)?;
            judged = Self::member_held(kinds, judged, *member, &pin, &state, || standing.members_of(*member, pin.name()))?;
        }
        Ok(judged)
    }
}
