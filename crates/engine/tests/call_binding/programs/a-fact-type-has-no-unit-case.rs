// expect: E0599 no variant, associated function, or constant named `Unit`
// A fact is never a relation to another unit: the seven fact types hold no case for a unit's id.
pub fn wrong() -> base::fact::FactType {
    base::fact::FactType::Unit
}
