// expect: compiles
// Beside the wrong programs of this crate: a proven trigger gives the time it was proven at.
pub fn right(trigger: &trigger::Trigger) -> i64 {
    trigger.time()
}
