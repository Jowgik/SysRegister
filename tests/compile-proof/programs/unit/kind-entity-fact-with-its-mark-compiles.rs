// expect: compiles
// Beside kind-entity-fact-without-its-mark.rs: a fact is added with its mark, sensitive or not.
use unit::records::Stateful;
pub fn right(entity: unit::records::Entity, attribute: base::id::Uuid) -> Result<unit::records::Entity, unit::refusal::Refusal> {
    entity.with(attribute, unit::records::Sensitivity::Sensitive)
}
