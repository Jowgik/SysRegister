// expect: compiles
// Beside the program above: an agent kind made with its state attribute, its first state and the mark of its state fact.
pub fn right(state: base::id::Uuid) -> Result<unit::agent::Agent, unit::refusal::Refusal> {
    unit::agent::Agent::new(state, "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open)
}
