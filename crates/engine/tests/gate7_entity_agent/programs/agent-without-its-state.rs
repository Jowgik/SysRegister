// expect: E0061 this function takes 4 arguments but 0 arguments were supplied
// Every realized unit has a state (design.md 4.8, founder, 2026-11-16: "a realized unit has state and kind with values/actual state"): an agent kind is made with its state attribute, the state an agent starts in and the mark of its state fact, so an agent kind with no state is not a program.
pub fn wrong() -> Result<unit::agent::Agent, unit::refusal::Refusal> {
    unit::agent::Agent::new()
}
