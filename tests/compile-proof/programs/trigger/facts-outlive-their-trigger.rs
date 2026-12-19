// expect: E0505 cannot move out of `trigger` because it is borrowed
// Lifetimes (docs/design/rust-properties.md): a trigger lends its facts (`Trigger::facts(&self) -> &[Fact]`), so the facts
// it lent cannot be read after the trigger is gone: the reference never outlives the data it refers to.
pub fn wrong(trigger: trigger::Trigger) -> usize {
    let facts = trigger.facts();
    drop(trigger);
    facts.len()
}
