// expect: E0308 mismatched types
// `equal` takes two operands of one type: a whole number is not set beside a yes or no.
pub fn wrong(number: i64, flag: bool) -> operators::outcome::Outcome { operators::compare::Equatable::equal(&number, &flag) }
