// expect: E0599 no method named `valuing` found for struct `Starting`
// A holding changes only by the paths of a transaction (design.md, section 5): a start states facts and has no line of value to
// change a holding with. Its opening value is a path from a unit declared to owe.
pub fn wrong(version: &unit::shelf::Version<unit::records::Entity>) -> Result<engine::command::Starting, base::refusal::Refusal> {
    Ok(engine::command::Starting::of_version(version)?.valuing(loop {}))
}
