// expect: compiles
// Beside the three refused programs: a kind of a Start and a Join, no State, whose Join states its node's fact from a parameter.
pub fn right(state: base::id::Uuid) -> Result<unit::operations::Operation, unit::refusal::Refusal> {
    let steps = vec![unit::operations::Bound::start("unit", "member", &[])?, unit::operations::Bound::join("group", "unit", &[], &[(state, "opened")])?];
    unit::operations::Operation::declared(&[("opened", unit::operations::ParameterType::Fact(base::fact::FactType::Text))], action::operation::Operation::Start, steps, &[])
}
