// expect: E0061 takes 2 arguments but 1 argument was supplied
// Every fact of a kind is declared sensitive or not (founder, 2026-11-16: "yes, sensitive. sensitive can work for any unit, block, module"): `Entity::with` takes the fact's mark with its attribute, so a fact kind with no mark is a program that does not compile.
use unit::records::Stateful;
pub fn wrong(entity: unit::records::Entity, attribute: base::id::Uuid) -> Result<unit::records::Entity, unit::refusal::Refusal> {
    entity.with(attribute)
}
