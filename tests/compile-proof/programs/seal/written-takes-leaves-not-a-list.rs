// expect: E0308 mismatched types
// A table has at least one leaf, held by the type: an empty list is not given to a commit.
pub fn wrong() -> seal::written::Written { seal::written::Written::of(seal::table::Table::Triggers, Vec::new()) }
