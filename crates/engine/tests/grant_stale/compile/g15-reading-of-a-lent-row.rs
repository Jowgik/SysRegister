// expect: E0308 mismatched types
// Only a row read back (`VersionRow<Read>`) is read, never a row the engine is about to lend its store.
pub fn ask(command: engine::command::Command, lent: &record::state::VersionRow<base::mark::Lent>) -> engine::command::Command {
    command.reading(lent)
}
