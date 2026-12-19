// expect: E0308 mismatched types
// Decided 2026-11-13 (founder-rulings.md#trigger-and-action, "the store holds origin public keys only"; design.md E1): a key row is
// made from a public key, so a private key, which the engine never holds, is not a program.
pub fn wrong(wall: base::id::Uuid, tx: base::id::Uuid, key: &trigger::key::OriginKey) -> trigger::key::KeyRow {
    trigger::key::KeyRow::new(wall, tx, key, 0)
}
