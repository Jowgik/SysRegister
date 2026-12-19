// expect: compiles
// Beside agent-fact-without-its-mark.rs: an agent's fact is added with its mark, sensitive or not.
use unit::records::Stateful;
pub fn right(attribute: base::id::Uuid) -> Result<unit::agent::Agent, unit::refusal::Refusal> {
    unit::agent::Agent::new(loop {}, "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open)?.with(attribute, unit::records::Sensitivity::Sensitive)
}
