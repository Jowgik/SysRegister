// expect: E0624 method `restored_founds` is private
// A command read back from the store takes its founding flag from the stored bytes; a caller has no door to it.
pub fn wrong(command: engine::command::Command) -> engine::command::Command {
    command.restored_founds(engine::command::Founds::Not)
}
