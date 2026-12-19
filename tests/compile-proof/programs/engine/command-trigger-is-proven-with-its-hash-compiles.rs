// expect: compiles
// Beside the wrong programs of the command's hash: a command's trigger is taken from the command by the one door, which holds
// the trigger to the hash of the command (`Presented::verify`).
pub fn right(command: &engine::command::Command) -> engine::command::Presented {
    command.received()
}
