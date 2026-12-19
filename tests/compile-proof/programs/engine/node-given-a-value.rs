// expect: E0308 mismatched types
// A node holds no value (founder-rulings.md#atoms-and-units, "1. no."): a node is begun by its act with its facts only, so a
// line of value given to it is not a program. The call is the real one (its twin action/node-fact-start-compiles.rs); the
// one change is the lines of value given where the node's facts go.
pub fn wrong(
    trigger: trigger::Proven,
    lines: Vec<record::path::Move>,
    first: transaction::Transaction<engine::cause::Cause, base::mark::Lent>,
    entry: action::act::Entry<engine::cause::Cause>,
) -> Result<node::Node<engine::declaration::fact::CheckedFact>, action::refusal::Refusal> {
    action::act::Act::<engine::cause::Cause, engine::declaration::fact::CheckedFact>::begin(trigger, lines, first, &[], base::fact::Facts::None, entry).map(|act| act.node().clone())
}
