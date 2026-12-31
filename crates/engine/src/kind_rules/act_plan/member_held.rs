//! Adds one member to a node as its kind judges it, a unit or a node by the class of its own kind.

use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::kinds::{Held, WallKinds};
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use record::start::Under;
use std::collections::BTreeSet;
use unit::membership::Node;

impl ActPlan {
    /// `node` with `member`, held under `pin`, in `state`: a member whose kind is a membership kind is a node and is held with the
    /// members `inside` reads it to hold (design.md section 3: "the rest in a node nested inside it"), any other is a unit. The one
    /// place a member's sort is told, for the nodes after an act and the nodes as they stand.
    ///
    /// # Errors
    /// `UnitOfNoKindInForce` for a kind no version of which is in force.
    pub(super) fn member_held(kinds: &WallKinds, node: Node, member: Uuid, pin: &Under, state: &str, inside: impl FnOnce() -> BTreeSet<Uuid>) -> Result<Node, Rule> {
        match kinds.in_force(pin.name()).ok_or(Rule::UnitOfNoKindInForce)? {
            Held::Membership(_) => Ok(node.with_node(member, pin.name(), state, inside())),
            Held::Agent(_) | Held::Entity(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_) => Ok(node.with(member, pin.name(), state)),
        }
    }
}
