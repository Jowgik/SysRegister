// expect: E0061 this function takes 5 arguments but 4 arguments were supplied
// founder-rulings.md#atoms-and-units, 2026-11-17: "every unit must have a kind": a trigger's row read back from the store names the kind
// it is realized under, which its leaf covers, so a row with none is not a program.
pub fn wrong(received: trigger::claim::Received, time: i64, transaction: base::id::Uuid, leaf: [u8; 32]) -> Result<trigger::Row<'static, base::mark::Read>, trigger::refusal::Refusal> {
    trigger::Row::stored(received, time, transaction, leaf)
}
