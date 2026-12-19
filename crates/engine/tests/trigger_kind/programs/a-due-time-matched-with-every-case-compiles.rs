// expect: compiles
// Beside the wrong program of a due time: the match that names both cases.
pub fn right(due: &unit::triggers::Due) -> i64 {
    match due {
        unit::triggers::Due::Period { first, .. } => *first,
        unit::triggers::Due::Fact { .. } => 0,
    }
}
