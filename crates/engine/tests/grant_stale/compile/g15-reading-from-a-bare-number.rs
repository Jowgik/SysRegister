// expect: E0308 mismatched types
// A reading is made from a version row, never from a bare number.
pub fn ask(command: engine::command::Command) -> engine::command::Command {
    command.reading(&7_i64)
}
