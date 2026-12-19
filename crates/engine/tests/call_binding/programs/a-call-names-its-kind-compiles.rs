// expect: compiles
// Beside a-call-takes-no-start.rs: a call is made from its kind's name and version, its grant and its arguments.
pub fn right(origination: engine::command::Origination) -> Result<engine::grant::Call, engine::refusal::Refusal> {
    engine::grant::Call::new(origination, String::from("sells"), "sale", 1, action::operation::Operation::Move, &[])
}
