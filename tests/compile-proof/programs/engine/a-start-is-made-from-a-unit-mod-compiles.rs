// expect: compiles
// founder, 2026-11-20: "no runtime. all must be typed.": a start of a unit that holds its own mod is made from the mod of an entity or
// an agent kind version, which gives it its kind name, its version, its mod and its two sides; the caller names none of them.
pub fn right(made: &unit::mods::Mod<unit::records::Entity>, fact: engine::command::FactAsk) -> Result<engine::command::Starting, record::refusal::Refusal> {
    Ok(engine::command::Starting::of_mod(made)?.stating(fact))
}
