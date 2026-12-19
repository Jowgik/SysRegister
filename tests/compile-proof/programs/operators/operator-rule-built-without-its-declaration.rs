// expect: E0451 of struct `Rule` are private
// A rule is made only by `Rule::declared`, which refuses an operator that does not apply to its operands: its fields are private.
pub fn wrong(rule: operators::rule::Rule, left: operators::rule::Operand, right: operators::rule::Operand) -> operators::rule::Rule {
    operators::rule::Rule { left, right, ..rule }
}
