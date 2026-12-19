// expect: compiles
// A measure has one type, the record unit's id: a path names its measure by `base::id::Uuid`, no second measure type made from an id.
pub fn right(path: &record::path::Path) -> base::id::Uuid {
    path.measure()
}
