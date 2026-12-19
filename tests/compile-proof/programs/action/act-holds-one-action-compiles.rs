// expect: compiles
// Beside the wrong program: an act gives its one action.
pub fn right<C: transaction::outcome::Cause, F: node::fact::Checked>(act: &action::act::Act<C, F>) -> &action::Action {
    act.action()
}
