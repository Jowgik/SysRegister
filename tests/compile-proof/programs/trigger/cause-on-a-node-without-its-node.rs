// expect: E0063 missing field `node`
// A due time on a node holds the node in the same case as the time: a cause that aims at a node and names none does not compile, so a key that names its target is never made without the target.
pub fn wrong(due: i64) -> trigger::source::By {
    trigger::source::By::TimeOn { due }
}
