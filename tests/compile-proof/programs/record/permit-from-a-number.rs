// expect: E0599 no variant, associated function, or constant named `from_allows`
// A side is made from the stored number and no other flag or text: the one conversion is `Permit::from_number(i64)`.
pub fn wrong() -> record::value::Permit { record::value::Permit::from_allows(1_i64) }
