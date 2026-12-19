// expect: E0308 mismatched types
// founder-rulings.md, Decided 2026-11-15d, (6): "the node atom's types are generic over the checked fact, which only the
// writer's declaration check makes"; founder-rulings.md#identity-agent-permission: "no runtime. all must be typed." The writer's node states only
// `CheckedFact`, whose fields are private and whose one maker is `FactDeclaration::check`. The old door, a fact of a
// caller's own called checked (`NodeFact::Checked(fact)`), is not a program.
pub fn wrong(
    trigger: &trigger::Trigger,
    time: i64,
    attribute: base::id::Uuid,
) -> Result<node::Node<engine::declaration::fact::CheckedFact>, node::refusal::Refusal> {
    node::Node::<engine::declaration::fact::CheckedFact>::of_act(trigger, time, vec![base::fact::Fact::of(attribute, base::fact::FactValue::yes_no(true))])
}
