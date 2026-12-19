// expect: compiles
// Beside the wrong program: a key row is made from the public key of a private key, which keeps the secret with its origin.
pub fn right(wall: base::id::Uuid, tx: base::id::Uuid, key: &trigger::key::OriginKey) -> Result<trigger::key::KeyRow, trigger::refusal::Refusal> {
    trigger::key::KeyRow::new(wall, tx, key.public(), 0)
}
