// expect: compiles
use base::id::Uuid;
use engine::kind_rules::act_plan::{AssertedBy, Blocks, InMeasure, Pinning, Standing, Stated};
use std::collections::{BTreeMap, BTreeSet};

pub struct Nothing;

impl Standing for Nothing {
    fn fact(&self, _unit: Uuid, _attribute: Uuid) -> Stated {
        Stated::NeverStated
    }
    fn facts_of(&self, _unit: Uuid) -> Vec<base::fact::Fact> {
        Vec::new()
    }
    fn pin_of(&self, _unit: Uuid) -> Pinning {
        Pinning::UnknownUnit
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
    fn holding_of(&self, _unit: Uuid, _measure: Uuid) -> InMeasure {
        InMeasure::NeverOpened
    }
    fn blocks_containing(&self, _unit: Uuid) -> Blocks {
        Blocks::NotBuilt
    }
    fn agent_of(&self, _unit: Uuid, _attribute: Uuid) -> AssertedBy {
        AssertedBy::NeverStated
    }

}
