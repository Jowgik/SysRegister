// expect: E0308 mismatched types
// Option D (founder-rulings.md#atoms-and-units, "skip drill. accept d for now."): an act takes its transaction, the unit
// itself; a unit of another atom, a trigger here, where the transaction belongs is not a program.
pub fn wrong<C: transaction::outcome::Cause, F: node::fact::Checked>(
    proven: trigger::Proven,
    trigger: trigger::Trigger,
    entry: action::act::Entry<C>,
) -> Result<action::act::Act<C, F>, action::refusal::Refusal> {
    action::act::Act::<C, F>::begin(
        proven,
        Vec::new(),
        trigger,
        &[],
        base::fact::Facts::None,
        entry,
    )
}
