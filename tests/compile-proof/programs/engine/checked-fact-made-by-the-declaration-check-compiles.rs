// expect: compiles
// The control of checked-fact-is-made-only-by-the-declaration-check, checked-fact-is-not-converted-from-a-fact and
// own-checked-type-is-not-the-writers: the declaration check makes the checked fact, and the writer's node states it.
pub fn right(
    trigger: &trigger::Trigger,
    time: i64,
    declaration: &engine::declaration::fact::FactDeclaration,
) -> Result<Result<node::Node<engine::declaration::fact::CheckedFact>, node::refusal::Refusal>, engine::declaration::refusal::FactRefusal> {
    let checked = declaration.check(&base::fact::FactValue::yes_no(true))?;
    Ok(node::Node::<engine::declaration::fact::CheckedFact>::of_act(trigger, time, vec![checked]))
}
