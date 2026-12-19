// expect: E0599 no method named `starting` found
// A call holds the kind's name, its version, its grant and its arguments, and no way to start a unit: the change set is the writer's.
pub fn wrong(call: engine::grant::Call, start: engine::command::Starting) {
    let _called = call.starting(start);
}
