// expect: compiles
// Beside operator-rule-built-without-its-declaration.rs: the declaration, which judges the operator against its operands.
pub fn right(left: operators::rule::Operand, right: operators::rule::Operand) -> Result<operators::rule::Rule, operators::refusal::Refusal> {
    operators::rule::Rule::declared(left, operators::rule::Operator::LessThan, right)
}
