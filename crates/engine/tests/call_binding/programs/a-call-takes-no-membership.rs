// expect: E0599 no method named `beginning` found
// A call has no way to begin a node or to join or leave one: the memberships of a call are the expansion's.
pub fn wrong(call: engine::grant::Call, node: node::link::Beginning) {
    let _called = call.beginning(node);
}
