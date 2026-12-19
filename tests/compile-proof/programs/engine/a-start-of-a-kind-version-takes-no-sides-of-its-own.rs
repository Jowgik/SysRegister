// expect: E0061 this function takes 1 argument but 2 arguments were supplied
// founder, 2026-11-20: "no runtime. all must be typed.": a start gets its two sides from the entity kind version it is made from
// (`Startable::start_sides`), so a start whose sides differ from its kind's has no maker: `Starting::of_version` takes no sides.
pub fn wrong(version: &unit::shelf::Version<unit::records::Entity>, sides: record::value::Sides) -> Result<engine::command::Starting, base::refusal::Refusal> {
    engine::command::Starting::of_version(version, sides)
}
