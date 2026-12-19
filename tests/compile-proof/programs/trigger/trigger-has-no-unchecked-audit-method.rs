// expect: E0599 no method named `audited`
// The check of a stored trigger is not a method a caller may forget to call on a trigger already made: a `Trigger` is made
// checked, so it has no `audited`.
pub fn wrong(trigger: trigger::Trigger) -> Result<trigger::Trigger, trigger::refusal::Refusal> {
    trigger.audited()
}
