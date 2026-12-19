// expect: E0061 this function takes 2 arguments but 1 argument was supplied
// founder-rulings.md, 2026-11-17, "every unit must have a kind", and 2026-11-19, "make engine strict.": a transaction kind states the
// attributes its transactions may state, and the maker has no default, so a kind made with its effects alone is not a program.
pub fn wrong() -> Result<unit::transactions::Transaction, unit::refusal::Refusal> {
    unit::transactions::Transaction::allowing(&[unit::transactions::Effect::Fact])
}
