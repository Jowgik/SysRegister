// expect: compiles
// Beside the wrong programs of JG064: a command that declares declares and ends.
pub fn right(command: engine::command::DeclaringCommand, declaration: engine::command::Declare) -> engine::command::DeclaringCommand {
    command.declaring(declaration)
}
