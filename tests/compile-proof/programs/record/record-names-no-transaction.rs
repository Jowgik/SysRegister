// expect: E0433 cannot find module or crate `transaction` in this scope
// The record stands below the transaction (ADR 0004): record has no dependency on transaction, so a program in its closure that names it is not a program.
pub fn wrong() -> usize {
    let _ = transaction::Required::required;
    0
}
