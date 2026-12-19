// expect: compiles
// Beside the one above: a rule is operand, operator, operand, and the kind takes it by `ruled`.
pub fn right(stating: unit::membership::Stating) -> Result<unit::membership::Stating, unit::refusal::Refusal> {
    let rule = operators::rule::Rule::declared(
        operators::rule::Operand::Count(operators::rule::Filter::all()),
        operators::rule::Operator::GreaterThanOrEqual,
        operators::rule::Operand::Constant(operators::value::Value::fact(base::fact::FactValue::number(1))),
    )?;
    stating.ruled(rule)
}
