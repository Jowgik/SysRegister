// expect: E0599 no method named `table`
// The table of an entry is the key of the map that holds it, its one home.
pub fn wrong(entry: &seal::block::Entry) -> seal::table::Table { *entry.table() }
