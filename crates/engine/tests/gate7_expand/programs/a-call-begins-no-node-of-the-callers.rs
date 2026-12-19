// expect: E0599 no method named `beginning` found
// A call begins no node a caller made: the nodes a call begins, and their facts, are its kind's expansion (design.md 4.2).
pub fn wrong(call: engine::grant::Call, node: node::link::Beginning) {
    let _called = call.beginning(node);
}
