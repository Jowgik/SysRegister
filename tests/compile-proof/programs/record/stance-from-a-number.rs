// expect: E0599 no variant, associated function, or constant named `from_asserted`
// A stance is made from the stored number and no other flag or text: the one conversion is `Stance::from_number(i64)`.
pub fn wrong() -> record::fact::Stance { record::fact::Stance::from_asserted(1_i64) }
