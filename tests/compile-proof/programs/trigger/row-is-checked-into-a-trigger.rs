// expect: compiles
// Beside the wrong programs of this crate: a stored row becomes a trigger only through its check, which takes the trigger's facts
// as read from their table and can refuse.
pub fn right(row: trigger::Row, facts: Vec<base::fact::Fact>) -> Result<trigger::Trigger, trigger::refusal::Refusal> {
    row.checked(facts)
}
