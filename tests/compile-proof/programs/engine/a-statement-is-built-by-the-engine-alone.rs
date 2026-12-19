// expect: E0624 associated function `select` is private
// Bars 6 and 8 and design.md E6: the statement a read is made of is built by the engine alone; a caller outside it cannot hand
// the engine a statement of its own, which could join, nest or unite another wall's rows.
pub fn wrong<S>(statement: &S) {
    drop(engine::store::Prepared::select(statement));
}
