// expect: E0277 is not satisfied
// founder-rulings.md, Decided 2026-11-15d, (6): "the node atom's types are generic over the checked fact, which only the
// writer's declaration check makes". The old door was `NodeFact::Checked(fact)`, a public case that called any fact checked.
// A fact as a caller asks it (`Ask`, unchecked) is no checked fact: a node is not begun with one.
pub fn wrong(trigger: &trigger::Trigger, time: i64, attribute: base::id::Uuid) -> Result<node::Node<node::fact::Ask>, node::refusal::Refusal> {
    node::Node::of_act(trigger, time, vec![node::fact::Ask::Fact { attribute, value: base::fact::FactValue::yes_no(true) }])
}
