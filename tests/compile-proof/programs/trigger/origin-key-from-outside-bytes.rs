// expect: compiles
// Beside the wrong program of this crate: a key is made from outside bytes and answers with a Result.
pub fn right() -> Result<trigger::key::OriginKey, trigger::refusal::Refusal> {
    trigger::key::OriginKey::new(|_named| loop {}, &[0_u8; 32])
}
