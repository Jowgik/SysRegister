// expect: compiles
// An amount is the record unit's: a path's amount is the `i64` the record's parser admits (`record::path::Move::new`), and the
// transaction crate keeps no second amount type.
pub fn right(path: &record::path::Path) -> i64 {
    path.amount()
}
