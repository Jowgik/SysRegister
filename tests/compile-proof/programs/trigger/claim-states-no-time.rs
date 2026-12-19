// expect: E0061 takes 4 arguments but 5 arguments were supplied
// The time of a trigger is set by the system (founder-rulings.md#time), never stated by the origin that signs the claim: a claim
// given a time is not a program.
pub fn wrong() -> trigger::claim::Claim {
    trigger::claim::Claim::new(loop {}, |_name: trigger::claim::Named| loop {}, loop {}, loop {}, loop {})
}
