// expect: E0046 not all trait items implemented, missing: `agent_of`
use base::id::Uuid;
use engine::kind_rules::act_plan::{Pin, Standing};
use std::collections::{BTreeMap, BTreeSet};

pub struct Nothing;

impl Standing for Nothing {
    fn fact(&self, _unit: Uuid, _attribute: Uuid) -> Option<base::fact::FactValue> {
        None
    }
    fn facts_of(&self, _unit: Uuid) -> Vec<base::fact::Fact> {
        Vec::new()
    }
    fn pin_of(&self, _unit: Uuid) -> Option<Pin> {
        None
    }
    fn nodes_pinned(&self, _kind: &str) -> BTreeMap<Uuid, BTreeSet<Uuid>> {
        BTreeMap::new()
    }
    fn units_pinned(&self, _kind: &str) -> Vec<Uuid> {
        Vec::new()
    }
    fn nodes_holding(&self, _unit: Uuid) -> BTreeSet<Uuid> {
        BTreeSet::new()
    }
    fn holding_of(&self, _unit: Uuid, _measure: Uuid) -> Option<i64> {
        None
    }
    fn blocks_containing(&self, _unit: Uuid) -> Vec<Uuid> {
        Vec::new()
    }
}
