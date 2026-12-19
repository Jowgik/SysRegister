// expect: E0451 private
pub fn build(left: operators::rule::Operand, right: operators::rule::Operand) -> operators::rule::Rule {
    operators::rule::Rule { left, relation: loop {}, right }
}
