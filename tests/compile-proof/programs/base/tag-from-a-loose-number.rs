// expect: E0599 no variant, associated function, or constant named `of` found for enum `FactType` in the current scope
// A tag is one of the numbered cases and is read from a stored number only by `from_number`, which refuses an unknown one.
pub fn wrong() -> base::fact::FactType { base::fact::FactType::of(loop {}) }
