// expect: compiles
// the one way to name what a command read is a version row read back.
pub fn ask(command: engine::command::Command, row: &record::state::VersionRow<base::mark::Read>) -> engine::command::Command {
    command.reading(row)
}
