// expect: compiles
// Beside the wrong programs of the command's hash: a command parsed by a front and the trigger that arrived with it; the writer
// holds the trigger to the command's hash, so a trigger signed over another command is refused there, never run.
pub fn right(command: engine::command::Command) -> Option<engine::command::Command> {
    let arrived = command.signed().ok()?;
    Some(command.delivered(arrived))
}
