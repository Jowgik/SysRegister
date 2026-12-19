// expect: E0277 is not satisfied
// founder, 2026-11-20: "no runtime. all must be typed.": a start takes the mod of an entity or an agent kind version, so the mod of a
// kind of another class (a membership here) gives no start, and no sides are chosen beside it.
pub fn wrong(made: &unit::mods::Mod<unit::membership::Membership>) -> Result<engine::command::Starting, base::refusal::Refusal> {
    engine::command::Starting::of_mod(made)
}
