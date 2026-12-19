// expect: E0061 takes 4 arguments but 1 argument was supplied
// An entity is made with its state attribute, the state it starts in, the mark of its state fact and its access: the one maker takes both, so an entity with no first state is a program that does not compile.
pub fn wrong(state: base::id::Uuid) -> Result<unit::records::Entity, unit::refusal::Refusal> {
    unit::records::Entity::new(state)
}
