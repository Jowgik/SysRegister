// expect: E0277 is not satisfied
// A decimal is neither true nor false: `implies` is defined for the types of `Logical` only, a yes or no.
pub fn wrong(left: base::decimal::Decimal, right: base::decimal::Decimal) -> operators::outcome::Outcome { operators::compare::Logical::implies(left, right) }
