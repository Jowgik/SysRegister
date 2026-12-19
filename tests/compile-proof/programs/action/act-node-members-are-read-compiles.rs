// expect: compiles
// Beside the wrong program: the members of an act node are read from the act.
pub fn right<C: transaction::outcome::Cause, F: node::fact::Checked>(act: &action::act::Act<C, F>) -> usize {
    act.members().len()
}
