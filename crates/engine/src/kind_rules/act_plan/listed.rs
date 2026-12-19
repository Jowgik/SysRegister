//! Lists facts in the order of their attributes.

use crate::kind_rules::act_plan::parts::ActPlan;
use base::fact::{Fact, FactValue};
use base::id::Uuid;
use std::collections::BTreeMap;

impl ActPlan {
    /// The facts a node's rules read, in the order of their attributes.
    pub(super) fn listed(facts: &BTreeMap<Uuid, FactValue>) -> Vec<Fact> {
        facts.iter().map(|(attribute, value)| Fact::of(*attribute, value.clone())).collect()
    }
}
