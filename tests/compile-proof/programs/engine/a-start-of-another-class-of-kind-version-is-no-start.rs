// expect: E0277 is not satisfied
// founder, 2026-11-20: "no runtime. all must be typed.": a start takes the version of an entity kind, so the version of a kind of
// another class (a membership here) gives no start, and no sides are chosen beside it.
pub fn wrong(version: &unit::shelf::Version<unit::membership::Membership>) -> Result<engine::command::Starting, base::refusal::Refusal> {
    engine::command::Starting::of_version(version)
}
