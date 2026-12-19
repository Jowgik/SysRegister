// expect: E0599 no method named `union` found
// Bars 6 and 8 and design.md E6: a typed read holds no union with another select, so no arm of it reads another wall's rows.
pub fn wrong(other: engine::read::Read) {
    drop(engine::read::Read::<record::start::Start>::of().map(|read| read.union(other)));
}
