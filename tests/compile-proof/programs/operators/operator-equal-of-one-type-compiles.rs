// expect: compiles
// Beside operator-equal-of-two-types.rs: two operands of one type.
pub fn right(number: i64, other: i64) -> operators::outcome::Outcome { operators::compare::Equatable::equal(&number, &other) }
