// expect: E0599 no variant, associated function, or constant named `unit`
// The identity is never a fact naming a unit: no fact value is made of a unit's id.
pub fn wrong(id: base::id::Uuid) {
    let _fact = base::fact::FactValue::unit(id);
}
