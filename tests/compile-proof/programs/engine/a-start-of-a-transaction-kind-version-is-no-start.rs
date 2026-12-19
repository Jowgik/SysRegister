// expect: E0277 is not satisfied
// founder, 2026-11-20: "no runtime. all must be typed.": a start takes the version of an entity kind or of an agent kind, so the version of a
// transaction kind gives no start, and no sides are chosen beside it. A unit started under a transaction kind had a runtime case
// (gate7_kinds i1 and i2, `under(PLAIN, 1)`); the type refuses it.
pub fn wrong(version: &unit::shelf::Version<unit::transactions::Transaction>) -> Result<engine::command::Starting, base::refusal::Refusal> {
    engine::command::Starting::of_version(version)
}
