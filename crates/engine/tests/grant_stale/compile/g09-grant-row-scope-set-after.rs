// expect: E0616 field `scope` of struct `engine::grant::Row` is private
// A grant row read back holds its scope in a private field; nothing sets it after the row is made.
pub fn widen(row: &mut engine::grant::Row<base::mark::Read>) {
    row.scope = engine::grant::Clauses::open();
}
