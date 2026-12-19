// expect: E0061 this function takes 1 argument but 0 arguments were supplied
// founder-rulings.md#atoms-and-units, 2026-11-17: "every unit must have a kind. why would a unit not have a kind?": a start that
// names no kind is not a program; the typed maker takes the kind version, so a start made with none does not compile.
pub fn wrong() -> Result<engine::command::Starting, base::refusal::Refusal> {
    engine::command::Starting::of_version::<unit::records::Entity>()
}
