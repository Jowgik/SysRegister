// expect: compiles
// Beside the wrong programs: a key of its origin and its own id, each given by its name (the origin, the id, the agent), in any order.
pub fn right(origin: base::id::Uuid, id: base::id::Uuid, agent: base::id::Uuid) -> Result<trigger::key::OriginKey, trigger::refusal::Refusal> {
    use trigger::key::KeyNamed;
    trigger::key::OriginKey::new(|name| match name { KeyNamed::Id => id, KeyNamed::Origin => origin, KeyNamed::Agent => agent }, &[0_u8; 32])
}
