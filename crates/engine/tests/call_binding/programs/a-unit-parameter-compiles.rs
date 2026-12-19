// expect: compiles
// An operation declares a unit parameter typed by a unit kind, a step takes the unit from it, and a call hands in the unit's id.
pub fn declared(gold: base::id::Uuid) -> Result<unit::operations::Operation, unit::refusal::Refusal> {
    let steps = vec![unit::operations::Bound::start("shop", "shop unit", &[])?, unit::operations::Bound::path(gold, "price", "buyer", "shop")?];
    unit::operations::Operation::declared(
        &[("price", unit::operations::ParameterType::Fact(base::fact::FactType::Amount)), ("buyer", unit::operations::ParameterType::Unit(String::from("customer")))],
        action::operation::Operation::Move,
        steps,
        &[],
    )
}
pub fn called(origination: engine::command::Origination, buyer: base::id::Uuid) -> Result<engine::grant::Call, engine::refusal::Refusal> {
    engine::grant::Call::handing(origination, String::from("buys"), "buy", 1, action::operation::Operation::Move, &[], &[("buyer", buyer)])
}
