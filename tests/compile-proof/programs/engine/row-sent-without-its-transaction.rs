// expect: E0624 method `bound` is private
// Decided 2026-11-13 (design.md E4): a row is sent only by the database transaction of its wall, which holds the wall key and
// puts the row's tag in it; a statement bound and run outside it is not a program, so no row is written without its tag.
pub fn wrong(insert: &engine::store::Prepared) {
    drop(insert.bound());
}
