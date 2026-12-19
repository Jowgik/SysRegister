//! Reads the state a unit or a node stands in now.

use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::pinning::Pinning;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::act_plan::stated::Stated;
use crate::kind_rules::kinds::WallKinds;
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;

impl ActPlan {
    /// The state `id`, a unit or a node, stands in now, read by the state attribute of the kind it is pinned to in `kinds`.
    ///
    /// # Errors
    /// `NodeStateUnreadable` for an id that holds no kind, or a state never stated, taken back, or stated in a value that is no text;
    /// the refusal of `WallKinds::resolved`.
    pub(crate) fn state_of_now(standing: &impl Standing, kinds: &WallKinds, id: Uuid) -> Result<String, Rule> {
        let pin = match standing.pin_of(id) {
            Pinning::Under(pin) => pin,
            Pinning::GrantNode | Pinning::UnknownUnit => return Err(Rule::NodeStateUnreadable),
        };
        Self::state_now(standing, id, Self::state_attribute(kinds, &pin)?)
    }

    /// The text `id` states now under its state attribute `attribute`.
    ///
    /// # Errors
    /// `NodeStateUnreadable` for a state never stated, taken back, or stated in a value that is no text.
    pub(super) fn state_now(standing: &impl Standing, id: Uuid, attribute: Uuid) -> Result<String, Rule> {
        match standing.fact(id, attribute) {
            Stated::Holds(value) => value.text_or(Rule::NodeStateUnreadable).map(str::to_owned),
            Stated::NeverStated | Stated::TakenBack | Stated::Sealed(..) => Err(Rule::NodeStateUnreadable),
        }
    }
}
