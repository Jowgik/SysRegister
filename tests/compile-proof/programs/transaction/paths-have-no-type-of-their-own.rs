// expect: E0616 field `paths` of struct
// Ban 17: the paths are a private field of the transaction, which numbers and balances them; no type wraps the list.
pub fn wrong<C>(made: &transaction::Transaction<C>) -> usize {
    made.paths.len()
}
