//! Names the attribute a kind's units state their state by.

use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::kinds::{HeldState, StateOf, WallKinds};
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use record::start::Under;

impl ActPlan {
    /// The attribute the state of a unit or a node pinned to `pin` is stated by, in the kind it is held to.
    ///
    /// # Errors
    /// The refusal of `WallKinds::resolved`; `NodeStateUnreadable` for a kind with no state.
    pub(super) fn state_attribute(kinds: &WallKinds, pin: &Under) -> Result<Uuid, Rule> {
        match kinds.resolved(pin)?.state() {
            StateOf::By(attribute) => Ok(attribute),
            StateOf::Stateless => Err(Rule::NodeStateUnreadable),
        }
    }
}
