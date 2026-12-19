// expect: E0603 tuple struct constructor
pub fn wrong() -> fixture_sealed::Amount { fixture_sealed::Amount(loop {}) }
