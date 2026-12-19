// expect: E0004 non-exhaustive patterns
// A key asks both its ids by their names: a caller that names no key id is not a program (audit P1).
pub fn wrong(origin: base::id::Uuid) -> Result<trigger::key::OriginKey, trigger::refusal::Refusal> {
    use trigger::key::KeyNamed;
    trigger::key::OriginKey::new(|name| match name { KeyNamed::Origin => origin }, &[0_u8; 32])
}
