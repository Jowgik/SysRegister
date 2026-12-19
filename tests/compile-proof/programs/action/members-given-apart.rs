// expect: E0061 this function takes 6 arguments
// Memberships are made from the act's own atoms and its transaction's versions: an act takes no memberships beside them, so
// a seventh argument and more are not a program.
pub fn wrong<C: transaction::outcome::Cause, F: node::fact::Checked>(trigger: &trigger::Proven) -> Result<action::act::Act<C, F>, action::refusal::Refusal> {
    action::act::Act::<C, F>::begin(trigger, loop {}, loop {}, loop {}, loop {}, loop {}, loop {}, loop {})
}
