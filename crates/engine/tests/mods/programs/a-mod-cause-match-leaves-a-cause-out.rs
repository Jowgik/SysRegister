// expect: E0004 non-exhaustive patterns
// Every cause of a mod is named where it is read: a match over `ModRefusal` that leaves `BreaksUnit` out is refused, and no wildcard hides it.
pub fn wrong(cause: unit::mods::ModRefusal) -> &'static str {
    match cause {
        unit::mods::ModRefusal::Kind(_) => "kind",
        unit::mods::ModRefusal::ChangesNothing => "nothing",
    }
}
