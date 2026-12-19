// expect: compiles
// Beside the wrong program: an act gives the operation it called (docs/design.md, section 4.2: one operation, one act), which its
// act node records (section 3).
pub fn right<C: transaction::outcome::Cause, F: node::fact::Checked>(act: &action::act::Act<C, F>) -> action::operation::Called<C> {
    act.record().called()
}
