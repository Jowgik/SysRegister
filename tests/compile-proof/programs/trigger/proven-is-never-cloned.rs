// expect: E0277 Clone` is not satisfied
// Adversarial (2026-11-14): a proven claim has one owner, the act that writes its trigger: no second proven claim is made from
// one proof.
pub fn wrong(proven: &trigger::Proven) -> trigger::Proven {
    <trigger::Proven as Clone>::clone(proven)
}
