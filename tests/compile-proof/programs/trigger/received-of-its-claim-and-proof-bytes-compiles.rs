// expect: compiles
// Beside the wrong program: a claim delivered with the key its proof names and the proof's bytes is a received claim.
pub fn right(
    origin: base::id::Uuid,
    named: impl Fn(trigger::claim::Named) -> base::id::Uuid,
    payload: [u8; 32],
    custom: trigger::claim::Custom,
    key: base::id::Uuid,
    mac: &[u8],
) -> Result<trigger::claim::Received, trigger::refusal::Refusal> {
    trigger::claim::Received::restored(origin, named, payload, custom, key, mac)
}
