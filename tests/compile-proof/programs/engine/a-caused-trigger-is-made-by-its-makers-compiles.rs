// expect: compiles
// Beside the wrong program of an initiated trigger: the trigger unit's own makers of a trigger no key signs, a claim started by a
// kind and the proven claim it makes with the cause, which the writer is the one caller of.
pub fn right(named: impl Fn(trigger::claim::Named) -> base::id::Uuid, payload: [u8; 32], at: i64) -> Result<trigger::Proven, trigger::refusal::Refusal> {
    let claim = trigger::claim::Claim::started(&named, payload, trigger::claim::Custom::Absent)?;
    let caused = trigger::source::Caused::new("a kind", 1, trigger::source::By::Time(at))?;
    trigger::Proven::caused(claim, caused, at, base::fact::Facts::None)
}
