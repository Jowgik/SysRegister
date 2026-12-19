//! Reads the effects an act's parts have from its content.

use crate::command::Content;
use crate::kind_rules::act_plan::acting::Acting;
use crate::kind_rules::act_plan::parts::ActPlan;
use unit::transactions::Effect;

impl ActPlan {
    /// The act's reason and the effects of its parts: Value for a path, Fact for a start or a stated fact of a unit or a node, and
    /// Membership for a node begun or a join or leave. A start states its unit's facts and its kind, so it is a Fact part.
    pub(super) fn acting_of(content: &Content) -> Acting {
        let mut effects = Vec::new();
        if !content.moves().is_empty() {
            effects.push(Effect::Value);
        }
        let begun = content.links().begun();
        if !content.starts().is_empty() || content.changes().iter().any(|change| !change.facts().is_empty()) || begun.iter().any(|node| !node.facts().is_empty()) {
            effects.push(Effect::Fact);
        }
        if !begun.is_empty() || !content.links().steps().is_empty() {
            effects.push(Effect::Membership);
        }
        Acting::of(content.reason(), &effects)
    }
}
