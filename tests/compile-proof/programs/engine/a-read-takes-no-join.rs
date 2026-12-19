// expect: E0599 no method named `left_join` found
// Bars 6 and 8 and design.md E6: a typed read holds conditions over its own unit's columns and no join, so it cannot reach
// the rows of another table, and so of another wall.
pub fn wrong() {
    drop(engine::read::Read::<record::start::Start>::of().map(|read| read.left_join(store::record::state::VersionColumn::Table)));
}
