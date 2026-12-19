// expect: E0599 no method named `push` found
// design.md section 3: an act node's members are derived from the act (its trigger, its action, its transaction and the units
// its transaction changed); they are read and never given, and written as no membership row.
pub fn wrong<C: transaction::outcome::Cause, F: node::fact::Checked>(act: &action::act::Act<C, F>, member: node::member::Member) {
    act.members().push(member);
}
