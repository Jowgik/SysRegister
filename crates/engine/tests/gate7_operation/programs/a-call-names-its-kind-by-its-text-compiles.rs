// expect: compiles
// Beside a-call-takes-no-kind-body.rs: a call names the kind by its text and its version.
pub fn right(command: engine::command::Command) -> Result<engine::command::Command, unit::refusal::Refusal> {
    command.calling("a kind", 1, action::operation::Operation::Start, &[])
}
