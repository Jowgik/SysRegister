// expect: compiles
// Beside the wrong program: the facts a trigger lends are read while the trigger still holds them.
pub fn right(trigger: trigger::Trigger) -> usize {
    let facts = trigger.facts();
    let count = facts.len();
    drop(trigger);
    count
}
