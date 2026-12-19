// expect: E0599 no method named `starting`
// A command that declares has no call to start a unit (JG064, held by the compiler).
pub fn wrong(command: engine::command::DeclaringCommand, start: engine::command::Starting) -> engine::command::DeclaringCommand {
    command.starting(start)
}
