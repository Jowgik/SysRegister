// expect: compiles
// The same kind made with its attributes stated: the empty list is the developer's explicit choice that no transaction of the kind states a fact.
pub fn right() -> Result<unit::transactions::Transaction, unit::refusal::Refusal> {
    unit::transactions::Transaction::allowing(&[unit::transactions::Effect::Fact], &[])
}
