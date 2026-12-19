// expect: E0061 this function takes 6 arguments but 5 arguments were supplied
// founder-rulings.md#atoms-and-units, 2026-11-17: "every unit must have a kind": a transaction is made under the kind and version it is
// realized under (`record::start::Under`), so a transaction of no kind is not a program.
pub fn wrong<C: transaction::outcome::Cause>(by: transaction::Trigged, id: base::id::Uuid, reason: &str, time: i64, changes: transaction::changes::Changes) -> Result<transaction::Transaction<C>, transaction::refusal::Refusal> {
    transaction::Transaction::applied(by, id, reason, time, changes)
}
