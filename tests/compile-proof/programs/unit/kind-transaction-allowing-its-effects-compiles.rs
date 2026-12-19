// expect: compiles
// Beside kind-transaction-without-its-effects.rs: a transaction kind is made by the effects it allows, and a kind that allows none is refused there.
pub fn right() -> Result<unit::transactions::Transaction, unit::refusal::Refusal> {
    unit::transactions::Transaction::allowing(&[unit::transactions::Effect::Value, unit::transactions::Effect::Fact], &[])
}
