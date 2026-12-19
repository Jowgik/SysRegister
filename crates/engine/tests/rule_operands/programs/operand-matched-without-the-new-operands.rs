// expect: E0004 non-exhaustive patterns
pub fn kind(operand: &operators::rule::Operand) -> u8 {
    match operand {
        operators::rule::Operand::ActTime => 1,
        operators::rule::Operand::ActAgent => 2,
        operators::rule::Operand::Stated(_) => 3,
    }
}
