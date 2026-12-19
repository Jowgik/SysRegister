// expect: compiles
// The control of node-is-not-given-a-fact-as-asked and node-takes-its-facts-as-node-facts: a node is begun with the checked
// fact it is given, of the type its caller instantiates it with; the node crate makes none.
pub fn right<F: node::fact::Checked>(trigger: &trigger::Trigger, time: i64, facts: Vec<F>) -> Result<node::Node<F>, node::refusal::Refusal> {
    node::Node::of_act(trigger, time, facts)
}
