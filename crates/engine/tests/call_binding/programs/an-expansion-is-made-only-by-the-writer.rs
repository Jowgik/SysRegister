// expect: error: cannot construct `Content` with struct literal syntax due to private fields
// A content is made by the writer from the act's parts, never by a caller's own struct literal.
pub fn wrong() -> engine::command::Content {
    engine::command::Content { }
}
