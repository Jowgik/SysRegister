// expect: compiles
// Beside kind-mod-without-its-constructor.rs: a mod is made from the kind version it modifies and read by what it does to it.
pub fn right(base: &unit::shelf::Version<unit::transactions::Transaction>, body: unit::transactions::Transaction) -> Result<std::collections::BTreeSet<unit::mods::Change>, unit::mods::ModRefusal> {
    Ok(unit::mods::Mod::of(base, body)?.shift(base)?)
}
