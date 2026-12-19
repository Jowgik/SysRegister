//! The id of an act's action.

use base::id::{self, Uuid};
use base::leaf::Field;
use base::refusal::Refusal as UnitRefusal;
use trigger::Trigger;

/// The tag of the seed an act's action's id is issued from; its node's is the node unit's (`Node::of_act`).
const ACTION_TAG: &str = "act.action";

/// The id of the action of the act `trigger` starts, issued here and never by a caller.
///
/// The id is a function of the trigger as the writer proved it, whose leaf holds the time the writer gave it, so the id is a
/// function of the commit: the same acts in the same commit order, at the same times, give the same ids, and the same acts
/// in another order are given other ids (founder-rulings.md#transaction, rule 6). The id's time field is that commit time;
/// its bits are the id's own rule (`id::derive`), never written here.
pub(super) fn derived(trigger: &Trigger) -> Result<Uuid, UnitRefusal> {
    id::derived(ACTION_TAG, &[Field::Leaf(trigger.leaf())], trigger.time())
}
