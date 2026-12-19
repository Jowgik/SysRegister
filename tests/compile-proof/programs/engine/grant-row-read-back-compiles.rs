// expect: compiles
// Beside grant-row-lent-is-made-only-by-the-engine: a caller outside the engine holds a grant row read back from the store,
// which the store never writes again (`Row<Read>`).
pub fn right(row: &engine::grant::Row<base::mark::Read>) -> (base::id::Uuid, base::id::Uuid, action::operation::Operation) {
    (row.wall(), row.node(), row.operation())
}
