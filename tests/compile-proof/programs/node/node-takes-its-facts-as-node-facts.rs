// expect: E0277 is not satisfied
// design.md E7: a node is started with its facts as the checked fact the writer's declaration check made (founder-rulings.md,
// Decided 2026-11-15d, (6)); a bare fact of a caller's own is no checked fact, so it is not a program.
pub fn wrong(trigger: &trigger::Trigger, time: i64, facts: Vec<base::fact::Fact>) -> Result<node::Node<base::fact::Fact>, node::refusal::Refusal> {
    node::Node::of_act(trigger, time, facts)
}
