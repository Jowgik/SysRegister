// expect: E0599 parts
// The view that names every part of a command is a module of the command, never reached from outside the engine.
pub fn wrong(command: &engine::command::Command) {
    let _view = command.parts();
}
