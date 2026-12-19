// expect: compiles
// Beside the wrong program of this crate: a claim is made from outside text for its custom key and answers with a Result.
pub fn right() -> Result<trigger::claim::Claim, trigger::refusal::Refusal> {
    trigger::claim::Claim::new(loop {}, |_name: trigger::claim::Named| loop {}, loop {}, trigger::claim::Custom::Key(String::from("order-1")))
}
