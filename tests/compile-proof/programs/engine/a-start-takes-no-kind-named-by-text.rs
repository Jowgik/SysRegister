// expect: E0308 mismatched types
// founder, 2026-11-20: "no runtime. all must be typed.": `Starting::of_version` takes the version of a kind, not a kind's name and
// version number written as text and digits, so a start is not made by naming a kind (here one nobody declared). What the type does
// not hold: `Version::stored` is public and builds a version for any name, and the wall's kinds are read at the act (`UnitOfNoKindInForce`).
pub fn wrong() -> Result<engine::command::Starting, base::refusal::Refusal> {
    engine::command::Starting::of_version("a kind nobody declared")
}
