// expect: E0599 no method named `stating` found
// A call states no fact a caller wrote: the fact of the node it begins comes from its kind's Join step and the call's argument.
pub fn wrong(call: engine::grant::Call, fact: node::fact::Ask) {
    let _called = call.stating(fact);
}
