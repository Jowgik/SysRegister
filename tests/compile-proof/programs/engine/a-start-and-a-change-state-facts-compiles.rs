// expect: compiles
// Beside the wrong programs of a line of value: a start and a change state facts, and the paths of the command's transaction
// are the only thing that moves value. The start is made from the typed kind version (`Starting::of_version`).
pub fn right(
    version: &unit::shelf::Version<unit::records::Entity>,
    fact: engine::command::FactAsk,
) -> Result<(engine::command::Starting, engine::command::Changing), record::refusal::Refusal> {
    Ok((engine::command::Starting::of_version(version)?.stating(fact.clone()), engine::command::Changing::new(loop {}).stating(fact)))
}
