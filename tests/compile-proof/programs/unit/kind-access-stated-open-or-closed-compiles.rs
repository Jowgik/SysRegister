// expect: compiles
// Beside the three programs above: an entity, an agent and a membership kind each state their access, open or closed, and read it back by an exhaustive match with no wildcard arm.
pub fn right(state: base::id::Uuid) -> Result<i64, unit::refusal::Refusal> {
    use unit::access::Access;
    let entity = unit::records::Entity::new(state, "open", unit::records::Sensitivity::NotSensitive, Access::Closed)?;
    let agent = unit::agent::Agent::new(state, "active", unit::records::Sensitivity::NotSensitive, Access::Open)?;
    let nodes = unit::membership::Membership::stating(state, unit::records::Sensitivity::NotSensitive, Access::Closed, &["open"], &["member"], unit::membership::Direction::Flat)?;
    let _kept = nodes;
    Ok(match (entity.access(), agent.access()) {
        (Access::Open, Access::Open) => 1,
        (Access::Open, Access::Closed) => 2,
        (Access::Closed, Access::Open) => 3,
        (Access::Closed, Access::Closed) => 4,
    })
}
