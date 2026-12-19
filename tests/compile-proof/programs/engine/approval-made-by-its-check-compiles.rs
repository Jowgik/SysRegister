// expect: compiles
// The control of approval-is-made-only-by-its-check: the declaration's check makes the approval, its yes or no the checked
// fact the writer's node states.
pub fn right(
    trigger: &trigger::Trigger,
    time: i64,
    declaration: &engine::declaration::fact::FactDeclaration,
) -> Result<Result<node::Node<engine::declaration::fact::CheckedFact>, node::refusal::Refusal>, engine::declaration::refusal::FactRefusal> {
    let approval = declaration.approve(node::fact::Decision::Approved)?;
    Ok(node::Node::<engine::declaration::fact::CheckedFact>::of_act(trigger, time, vec![engine::declaration::fact::CheckedFact::from(approval)]))
}
