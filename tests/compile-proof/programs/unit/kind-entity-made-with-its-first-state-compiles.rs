// expect: compiles
// Beside the two programs above: an entity is made with its state and its first state, and declares no measures until it says so, so a value move on it is refused.
pub fn right(state: base::id::Uuid) -> Result<bool, unit::refusal::Refusal> {
    let entity = unit::records::Entity::new(state, "open", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open)?;
    Ok(*entity.value() == unit::records::Valued::Undeclared)
}
