// expect: compiles
// Beside the wrong program: a node is begun by its act, with the checked facts it states (the writer's, made only by its
// declaration check: founder-rulings.md, Decided 2026-11-15d, (6)).
pub fn right<C: transaction::outcome::Cause, F: node::fact::Checked + Clone>(
    trigger: trigger::Proven,
    facts: Vec<F>,
    first: transaction::Transaction<C>,
    entry: action::act::Entry<C>,
) -> Result<node::Node<F>, action::refusal::Refusal> {
    action::act::Act::begin(trigger, facts, first, &[], base::fact::Facts::None, entry).map(|act| act.node().clone())
}
