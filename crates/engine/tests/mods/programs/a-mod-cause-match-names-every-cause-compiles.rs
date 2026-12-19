// expect: compiles
// The control: a match that names every cause of a mod compiles.
pub fn right(cause: unit::mods::ModRefusal) -> &'static str {
    match cause {
        unit::mods::ModRefusal::Kind(_) => "kind",
        unit::mods::ModRefusal::ChangesNothing => "nothing",
        unit::mods::ModRefusal::BreaksUnit => "breaks",
    }
}
