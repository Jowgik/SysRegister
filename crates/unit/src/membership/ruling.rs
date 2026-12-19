//! A node judged by the rules its kind declares over it.

use crate::membership::kind::Membership;
use crate::refusal::Refusal;
use base::fact::Fact;
use base::id::Uuid;
use operators::rule::{Context, NodeMember};

impl Membership {
    /// Every rule the kind declares holds for the node as it stands: its id, its facts and all its members, each with its kind,
    /// its state and its facts, at `act_time`. Called with the node as it will stand after each join, leave, state move or fact
    /// change that touches it, in the order the rules were declared; the first that does not hold is the refusal.
    ///
    /// # Errors
    /// `Operator` of the first rule that does not hold, or that cannot be read (a fact missing, a sum past the range of an
    /// integer, a minimum or a maximum over no member).
    pub fn judged(&self, node: Uuid, facts: &[Fact], members: &[NodeMember<'_>], act_time: i64) -> Result<(), Refusal> {
        let context = Context::of_node(node, facts, members, act_time)?;
        self.node_rules.judge(&context)
    }
}
