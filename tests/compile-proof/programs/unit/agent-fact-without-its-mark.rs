// expect: E0061 takes 2 arguments but 1 argument was supplied
// Every fact of a kind is declared sensitive or not (founder, 2026-11-16: "yes, sensitive. sensitive can work for any unit, block, module"), an agent's as an entity's: `Agent::with` takes the mark with the attribute.
use unit::records::Stateful;
pub fn wrong(agent: unit::agent::Agent, attribute: base::id::Uuid) -> Result<unit::agent::Agent, unit::refusal::Refusal> {
    agent.with(attribute)
}
