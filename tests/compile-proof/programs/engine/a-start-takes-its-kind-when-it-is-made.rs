// expect: E0061 this function takes 1 argument but 0 arguments were supplied
// founder-rulings.md#atoms-and-units, 2026-11-17: "every unit must have a kind": a start is made from the kind version it is
// realized under, an agent's as well as an entity's, so a start of an agent that names no kind is not a program, on every wall.
pub fn wrong() -> Result<engine::command::Starting, base::refusal::Refusal> {
    engine::command::Starting::of_version::<unit::agent::Agent>()
}
