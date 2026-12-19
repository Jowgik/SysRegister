// expect: E0061 takes 4 arguments but 3 arguments were supplied
// An entity kind states whether its units are open to a primitive act or closed to all but a call of an operation (design.md 4.4): the one maker takes it, with no default, so an entity kind that states neither is a program that does not compile.
pub fn wrong(state: base::id::Uuid) -> Result<unit::records::Entity, unit::refusal::Refusal> {
    unit::records::Entity::new(state, "open", unit::records::Sensitivity::NotSensitive)
}
