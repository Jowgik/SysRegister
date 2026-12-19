// expect: E0004 non-exhaustive patterns: `By::TimeOn { .. }` and `By::ActOn { .. }` not covered
// A cause that aims at a node is a case of its own, `TimeOn`: a match on the cause that names a due time and an act and leaves the case out does not compile, so no reader of a cause skips the node it names, and no arm stands in for it.
pub fn wrong(by: trigger::source::By) -> i64 {
    match by {
        trigger::source::By::Time(due) => due,
        trigger::source::By::Act(_act) => 0,
    }
}
