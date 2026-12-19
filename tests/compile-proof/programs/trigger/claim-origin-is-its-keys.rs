// expect: E0308 mismatched types
// A claim's origin is the origin of the key that holds it, never a bare id of the caller's (audit P1).
pub fn wrong(origin: base::id::Uuid) -> Result<trigger::claim::Claim, trigger::refusal::Refusal> {
    trigger::claim::Claim::new(origin, |_name: trigger::claim::Named| loop {}, loop {}, trigger::claim::Custom::Absent)
}
