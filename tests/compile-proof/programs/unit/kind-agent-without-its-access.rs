// expect: E0061 takes 4 arguments but 3 arguments were supplied
// An agent kind states its access as an entity kind does (design.md 4.4): the one maker takes it, with no default.
pub fn wrong(state: base::id::Uuid) -> Result<unit::agent::Agent, unit::refusal::Refusal> {
    unit::agent::Agent::new(state, "active", unit::records::Sensitivity::NotSensitive)
}
