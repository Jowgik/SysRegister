// expect: E0599 no method named `with_action` found
// design.md 4.2: one operation is one act, and an act holds one action. No method gives an act another action.
pub fn wrong<C: transaction::outcome::Cause, F: node::fact::Checked>(act: action::act::Act<C, F>, other: action::Action) -> action::act::Act<C, F> {
    act.with_action(other)
}
