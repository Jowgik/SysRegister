// expect: E0308 mismatched types
// The facts of a trigger, an action or a transaction are `CheckedFacts`, either none or these (audit F1, F2): an empty list
// is not accepted for "none" or for "this refused part states none".
pub fn wrong() -> usize {
    let _refused = transaction::Transaction::<engine::cause::Cause, _>::refused(&transaction::Trigged::by(loop {}), loop {}, loop {}, loop {}, loop {}, loop {}, Vec::<engine::declaration::fact::CheckedFact>::new());
    0
}
