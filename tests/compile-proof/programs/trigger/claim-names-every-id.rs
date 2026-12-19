// expect: E0004 non-exhaustive patterns
// A claim asks every id by its name: a caller that names no action is not a program (audit P1).
pub fn wrong(
    key: &trigger::key::OriginKey,
    wall: base::id::Uuid,
    id: base::id::Uuid,
    agent: base::id::Uuid,
) -> Result<trigger::claim::Claim, trigger::refusal::Refusal> {
    use trigger::claim::Named;
    trigger::claim::Claim::new(key, |name| match name { Named::Wall => wall, Named::Id => id, Named::Agent => agent }, loop {}, trigger::claim::Custom::Absent)
}
