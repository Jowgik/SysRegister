// expect: compiles
// Beside entity-rule-as-a-bare-comparison.rs: an entity takes a rule made by `Rule::declared`, a value of the operators crate.
use unit::records::Stateful;
pub fn right(entity: unit::records::Entity, left: operators::rule::Operand, right: operators::rule::Operand) -> Result<unit::records::Entity, unit::refusal::Refusal> {
    let rule = operators::rule::Rule::declared(left, operators::rule::Operator::Equal, right)?;
    entity.ruled(rule)
}
