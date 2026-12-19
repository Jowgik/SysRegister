// expect: compiles
// A line number is the record unit's, an `i64` numbered by `record::path::Path::lines`; the transaction crate keeps no second line type.
pub fn right(path: &record::path::Path) -> i64 {
    path.line()
}
