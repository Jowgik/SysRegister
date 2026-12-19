// expect: E0599 no associated function or constant named `person` found for struct `unit::agent::Agent`
// The core tells agents apart nowhere (founder-rulings.md#identity-agent-permission, 2026-11-09: "person, company, AI agents are representations, same as kinds."; 2026-11-18: "for jowgik api, it doesn't matter if a person or company or ai is working."): `Agent` has one maker, so no agent of a person, a company or an AI is a different kind of agent.
pub fn wrong() -> unit::agent::Agent {
    unit::agent::Agent::person()
}
