// expect: E0451 of struct `unit::transactions::Transaction` are private
// A transaction kind is applied whole or refused whole (founder-rulings.md#transaction, rule 1): `Transaction` has no public field, so no kind stands with no effect to allow or with an atomicity chosen by a caller.
pub fn wrong() -> unit::transactions::Transaction {
    unit::transactions::Transaction { atomicity: unit::transactions::Atomicity::Whole, effects: std::collections::BTreeSet::new(), attributes: loop {} }
}
