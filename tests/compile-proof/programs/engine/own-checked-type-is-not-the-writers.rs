// expect: E0308 mismatched types
// founder-rulings.md, Decided 2026-11-15d, (6): `node::fact::Checked` is open, and anyone implements it, so its methods only
// read: a type of a caller's own that implements it is no `CheckedFact`, and the writer's node takes only `CheckedFact`.
pub struct Mine {
    attribute: base::id::Uuid,
    value: base::fact::FactValue,
}

impl node::fact::Checked for Mine {
    fn attribute(&self) -> base::id::Uuid {
        self.attribute
    }

    fn value(&self) -> &base::fact::FactValue {
        &self.value
    }
}

pub fn wrong(trigger: &trigger::Trigger, time: i64, mine: Mine) -> Result<node::Node<engine::declaration::fact::CheckedFact>, node::refusal::Refusal> {
    node::Node::<engine::declaration::fact::CheckedFact>::of_act(trigger, time, vec![mine])
}
