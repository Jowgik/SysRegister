// expect: E0308 mismatched types
// A call hands in a unit as an id, beside its fact arguments; a fact value is no unit argument.
pub fn wrong(origination: engine::command::Origination) -> Result<engine::grant::Call, engine::refusal::Refusal> {
    engine::grant::Call::handing(origination, String::from("buys"), "buy", 1, action::operation::Operation::Move, &[], &[("buyer", base::fact::FactValue::number(1))])
}
