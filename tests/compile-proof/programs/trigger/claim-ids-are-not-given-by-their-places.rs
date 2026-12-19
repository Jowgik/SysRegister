// expect: E0061 takes 4 arguments but 7 arguments were supplied
// A claim's ids are given by their names (`Named`), never by their places in a list (audit P1; founder-rulings.md#atoms-and-units:
// "calls take the unit, never a bare id"): the agent and the action given in each other's places is not a program.
pub fn wrong(
    key: &trigger::key::OriginKey,
    wall: base::id::Uuid,
    id: base::id::Uuid,
    agent: base::id::Uuid,
    action: base::id::Uuid,
) -> Result<trigger::claim::Claim, trigger::refusal::Refusal> {
    trigger::claim::Claim::new(key, wall, id, action, agent, loop {}, None)
}
