// expect: E0308 mismatched types
// Option D: an act begins from its trigger, the unit itself ("calls take the unit, never a bare id"); the trigger's bare id
// where the trigger belongs is not a program.
pub fn wrong<C: transaction::outcome::Cause, F: node::fact::Checked>(
    trigger: base::id::Uuid,
    first: transaction::Transaction<C>,
    entry: action::act::Entry<C>,
) -> Result<action::act::Act<C, F>, action::refusal::Refusal> {
    action::act::Act::<C, F>::begin(
        trigger,
        Vec::new(),
        first,
        &[],
        base::fact::Facts::None,
        entry,
    )
}
