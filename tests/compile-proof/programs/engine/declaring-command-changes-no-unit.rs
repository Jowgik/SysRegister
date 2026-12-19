// expect: E0599 no method named `changing`
// A command that declares has no call to change a unit (JG064, held by the compiler).
pub fn wrong(command: engine::command::DeclaringCommand, change: engine::command::Changing) -> engine::command::DeclaringCommand {
    command.changing(change)
}
