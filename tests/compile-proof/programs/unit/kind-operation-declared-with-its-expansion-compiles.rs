// expect: compiles
// Beside kind-operation-without-its-expansion.rs: an operation kind is declared with its parameters, its grant and its steps, judged together.
pub fn right(attribute: base::id::Uuid) -> Result<unit::operations::Operation, unit::refusal::Refusal> {
    let step = unit::operations::Bound::state("unit", &[(attribute, "note")])?;
    unit::operations::Operation::declared(
        &[("note", unit::operations::ParameterType::Fact(base::fact::FactType::Text)), ("unit", unit::operations::ParameterType::Unit(String::from("customer")))],
        action::operation::Operation::State,
        vec![step],
        &[(attribute, unit::records::Sensitivity::NotSensitive)],
    )
}
