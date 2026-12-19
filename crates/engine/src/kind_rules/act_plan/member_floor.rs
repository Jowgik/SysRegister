//! Reads whether a kind holds a member to a least count of nodes.

use crate::kind_rules::act_plan::followed::Followed;
use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::kinds::{Held, WallKinds};
use crate::kind_rules::refusal::Rule;
use record::start::Under;

impl ActPlan {
    /// Whether a member of a node of the kind `pin` holds its unit to must be in at least one node of some state: a count on the
    /// member's side with a floor. Then a member of a node the act reaches only through another member is judged by every node it is
    /// in, and the nodes read are the act's nodes joined through their members as far as they reach (`blocks_of`).
    ///
    /// # Errors
    /// The refusal of `WallKinds::resolved`.
    pub(super) fn member_floor(kinds: &WallKinds, pin: &Under) -> Result<Followed, Rule> {
        let held = kinds.resolved(pin)?;
        let body = match held.as_ref() {
            Held::Membership(kind) => kind.body(),
            Held::Agent(_) | Held::Entity(_) | Held::Operation(_) | Held::Transaction(_) | Held::Trigger(_) => return Ok(Followed::Touched),
        };
        let floored = body.node_states().iter().any(|node| body.member_states().iter().any(|member| body.rule(node, member).is_some_and(|(_per_node, per_member)| per_member.lowest() > 0)));
        Ok(if floored { Followed::Members } else { Followed::Touched })
    }
}
