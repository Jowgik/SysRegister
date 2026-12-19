// expect: E0308 mismatched types
// design.md E7: a trigger is written from a proven claim, which only `Received::verify` makes, and the id of the transaction
// of its act; a claim as it was received, not yet proven, is not a program.
pub fn wrong(received: &trigger::claim::Received, transaction: base::id::Uuid, under: record::start::Under) -> usize {
    let _trigger = trigger::Trigger::written(received, transaction, under);
    0
}
