// expect: compiles
// Beside operation-time-guard-as-a-bare-comparison.rs: an operation takes a time guard made by `Rule::declared`.
pub fn right(operation: unit::operations::Operation, end: base::id::Uuid) -> Result<unit::operations::Operation, unit::refusal::Refusal> {
    let fact = operators::rule::Operand::Fact { holder: operators::rule::Holder::Unit, attribute: end, fact_type: base::fact::FactType::Time };
    let rule = operators::rule::Rule::declared(operators::rule::Operand::ActTime, operators::rule::Operator::LessThan, fact)?;
    operation.timed(rule)
}
