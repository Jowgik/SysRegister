// expect: E0061 this function takes 1 argument but 2 arguments were supplied
// A unit's identity is issued by the engine and never chosen (founder-rulings.md#atoms-and-units): a start given an id by its caller is not a
// program. The typed maker takes the kind version and nothing else.
pub fn wrong() -> Result<engine::command::Starting, base::refusal::Refusal> {
    engine::command::Starting::of_version::<unit::records::Entity>(loop {}, loop {})
}
