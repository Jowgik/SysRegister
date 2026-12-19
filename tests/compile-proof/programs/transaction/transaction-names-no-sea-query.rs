// expect: E0433 cannot find module or crate `sea_query` in this scope
// An atom crate holds no SQL builder (ban 13, ADR 0002; the store's units build the statements): transaction has no dependency on sea_query, so a program in its closure that names it is not a program.
pub fn wrong() -> usize {
    let _ = sea_query::Query::select();
    0
}
