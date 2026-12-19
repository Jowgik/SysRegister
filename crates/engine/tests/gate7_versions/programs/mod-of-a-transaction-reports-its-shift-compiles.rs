// expect: compiles
// A mod of a kind of this class reports what it does to the kind it modifies: add, tighten or loosen (design.md 4.7, glossary.md Mod: every level above the atoms takes mods).
pub fn right(base: &unit::shelf::Version<unit::transactions::Transaction>, body: unit::transactions::Transaction) -> Result<std::collections::BTreeSet<unit::mods::Change>, unit::mods::ModRefusal> {
    Ok(unit::mods::Mod::of(base, body)?.shift(base)?)
}
