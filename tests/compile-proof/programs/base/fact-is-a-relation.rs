// expect: E0599 no variant, associated function, or constant named `Id` found for enum `FactValue` in the current scope
// A fact holds no relation to another unit (founder-rulings.md#place): `FactValue` has no variant that names a unit.
pub fn wrong() -> base::fact::FactValue { base::fact::FactValue::Id(loop {}) }
