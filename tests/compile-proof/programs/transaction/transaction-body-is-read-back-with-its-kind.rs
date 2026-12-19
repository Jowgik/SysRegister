// expect: E0061 this function takes 7 arguments but 6 arguments were supplied
// founder-rulings.md#atoms-and-units, 2026-11-17: "every unit must have a kind": a transaction's header read back from the store names the
// kind it is realized under, which its leaf covers, so a body with none is not a program.
pub fn wrong<C: transaction::outcome::Cause>(wall: base::id::Uuid, id: base::id::Uuid, trigger: base::id::Uuid, reason: &str, time: i64, refusal: Option<i64>) -> Result<transaction::Body<C>, transaction::refusal::Refusal> {
    transaction::Body::stored(wall, id, trigger, reason, time, refusal)
}
