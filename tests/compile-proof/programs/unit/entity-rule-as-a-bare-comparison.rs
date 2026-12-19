// expect: E0308 mismatched types
// A kind declares a rule as data of the operators crate, never as a closure or a flag of its own (founder, 2026-11-17: "we can't keep adding rules. that's the vertical trap we fell with jowgik core and loopency."): `Entity::ruled` takes a `Rule`.
use unit::records::Stateful;
pub fn wrong(entity: unit::records::Entity) -> Result<unit::records::Entity, unit::refusal::Refusal> {
    entity.ruled(true)
}
