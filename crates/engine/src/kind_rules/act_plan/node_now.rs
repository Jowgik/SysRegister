//! Gives a node as it stands now, as its kind judges it.

use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::pinning::Pinning;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::kinds::WallKinds;
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use std::collections::BTreeSet;
use unit::membership::Node;

impl ActPlan {
    /// The node `node` as it stands now: its state, stated under `attribute`, and its members `members`, each in the state its own
    /// kind names.
    ///
    /// # Errors
    /// `NodeStateUnreadable` for a node or a member whose state cannot be read.
    pub(crate) fn node_now(standing: &impl Standing, kinds: &WallKinds, attribute: Uuid, node: Uuid, members: &BTreeSet<Uuid>) -> Result<Node, Rule> {
        let mut judged = Node::in_state(Self::state_now(standing, node, attribute)?.as_str());
        for member in members {
            let pin = match standing.pin_of(*member) {
                Pinning::Under(pin) => pin,
                Pinning::GrantNode | Pinning::UnknownUnit => return Err(Rule::NodeStateUnreadable),
            };
            let member_attribute = Self::state_attribute(kinds, &pin)?;
            judged = judged.with(*member, Self::state_now(standing, *member, member_attribute)?.as_str());
        }
        Ok(judged)
    }
}
