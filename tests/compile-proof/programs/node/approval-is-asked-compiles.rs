// expect: compiles
// The control of approval-is-not-stated-by-the-node: a caller asks for an approval as stated (`Ask::Approval`, unchecked); the
// writer's one check turns it into the checked fact a node takes, or refuses.
pub fn right(attribute: base::id::Uuid) -> node::fact::Ask {
    node::fact::Ask::Approval { attribute, decision: node::fact::Decision::Approved }
}
