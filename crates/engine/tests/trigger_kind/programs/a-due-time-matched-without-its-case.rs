// expect: E0004 non-exhaustive patterns: `&Due::Fact { .. }` not covered
// When a unit of a scheduled kind is due is a closed choice, the kind's own period or a time the unit states: a match over it that
// leaves a case out is not a program, so a due time added to the crates is a build error wherever due times are read.
pub fn wrong(due: &unit::triggers::Due) -> i64 {
    match due {
        unit::triggers::Due::Period { first, .. } => *first,
    }
}
