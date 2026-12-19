// expect: E0061 takes 2 arguments but 3 arguments were supplied
// A key's two ids are given by their names (`KeyNamed`), never by their places in a list (audit P1; founder-rulings.md#atoms-and-units:
// "calls take the unit, never a bare id"): the origin and the key's own id given in each other's places is not a program.
pub fn wrong(origin: base::id::Uuid, id: base::id::Uuid) -> Result<trigger::key::OriginKey, trigger::refusal::Refusal> {
    trigger::key::OriginKey::new(id, origin, &[0_u8; 32])
}
