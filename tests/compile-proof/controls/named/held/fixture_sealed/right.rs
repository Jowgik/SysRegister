// expect: compiles
pub fn right(amount: fixture_sealed::Amount) -> i64 { amount.minor_units() }
