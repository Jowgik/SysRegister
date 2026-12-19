//! Reads the state a unit or a node states in given facts.

use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::kinds::WallKinds;
use crate::kind_rules::refusal::Rule;
use base::fact::FactValue;
use base::id::Uuid;
use record::start::Under;
use std::collections::BTreeMap;

impl ActPlan {
    /// The text a unit or a node states under the state attribute of the kind `pin` names, in `facts`, read by its attribute.
    pub(super) fn state_in(kinds: &WallKinds, pin: &Under, facts: &BTreeMap<Uuid, FactValue>) -> Result<String, Rule> {
        let attribute = Self::state_attribute(kinds, pin)?;
        let stated = facts.get(&attribute).ok_or(Rule::NodeStateUnreadable)?;
        stated.text_or(Rule::NodeStateUnreadable).map(str::to_owned)
    }
}
