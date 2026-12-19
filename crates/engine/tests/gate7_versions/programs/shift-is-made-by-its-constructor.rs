// expect: E0425 cannot find type `Shift` in module `unit::mods`
// What a mod does to its kind is a set of changes made by `shift_by`; no `Shift` struct exists to be built from a caller's fields, so the engine reads what a class found and guesses nothing.
pub fn wrong() -> unit::mods::Shift {
    unit::mods::Shift { changes: std::collections::BTreeSet::new() }
}
