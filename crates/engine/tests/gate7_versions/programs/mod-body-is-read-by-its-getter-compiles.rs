// expect: compiles
// Beside mod-body-is-set-by-a-caller.rs: the body of a mod is read through its getter.
pub fn right(modded: &unit::mods::Mod<unit::transactions::Transaction>) -> &unit::transactions::Transaction {
    modded.body()
}
