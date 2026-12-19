// expect: E0599 no method named `changing` found
// A call has no way to state or take back a fact of a unit: the change set is the writer's.
pub fn wrong(call: engine::grant::Call, change: engine::command::Changing) {
    let _called = call.changing(change);
}
