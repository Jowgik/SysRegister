// expect: E0308 mismatched types
// Every attribute a kind describes is marked sensitive or not (founder-rulings.md#the-test): an attribute given with no mark is not a program.
pub fn wrong(attribute: base::id::Uuid) -> Result<unit::transactions::Transaction, unit::refusal::Refusal> {
    unit::transactions::Transaction::allowing(&[unit::transactions::Effect::Fact], &[attribute])
}
