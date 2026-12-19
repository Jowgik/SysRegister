// expect: E0308 mismatched types
// Bars 6 and 8 and design.md E6: a condition of a typed read holds a value of the store's cells, never an expression, so no
// subquery stands in it and reads another wall's rows.
pub fn wrong(inner: engine::read::Read<record::start::Start>) {
    drop(engine::read::Read::<record::start::Start>::of().map(|read| read.equals(store::record::start::StartColumn::Unit, inner)));
}
