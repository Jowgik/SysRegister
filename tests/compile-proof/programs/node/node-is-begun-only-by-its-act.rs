// expect: E0624 associated function `start` is private
// Adversarial (2026-11-14): a node is begun by its act, which issues its id from the trigger: no caller gives a node its id,
// wall, transaction or time.
pub fn wrong<F: node::fact::Checked>(id: base::id::Uuid, wall: base::id::Uuid, tx: base::id::Uuid) -> Result<node::Node<F>, node::refusal::Refusal> {
    node::Node::start(id, wall, tx, 0, Vec::new())
}
