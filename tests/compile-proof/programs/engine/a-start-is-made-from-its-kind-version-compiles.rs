// expect: compiles
// founder, 2026-11-20: "no runtime. all must be typed.": a start is made from the version of an entity kind, which gives it its
// kind name, its version and its two sides; the caller names neither.
pub fn right(version: &unit::shelf::Version<unit::records::Entity>, fact: engine::command::FactAsk) -> Result<engine::command::Starting, record::refusal::Refusal> {
    Ok(engine::command::Starting::of_version(version)?.stating(fact))
}
