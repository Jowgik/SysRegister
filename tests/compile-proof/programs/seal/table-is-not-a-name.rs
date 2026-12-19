// expect: E0308 mismatched types
// A commit names a table by its variant, never by a string the compiler cannot check.
pub fn wrong(leaves: seal::leaves::Leaves) -> seal::written::Written { seal::written::Written::of("transactions", leaves) }
