// expect: E0599 no variant, associated function, or constant named `Accounts` found for enum `Table` in the current scope
// The sealed tables are the variants of Table; a table the seal does not cover has none.
pub fn wrong() -> seal::table::Table { seal::table::Table::Accounts }
