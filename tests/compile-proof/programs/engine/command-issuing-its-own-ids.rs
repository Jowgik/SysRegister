// expect: compiles
// Beside the wrong programs of this crate: a command made from its trigger's origination, its reason and its paths alone; the
// engine issues the transaction's id when it is made.
pub fn right(origination: engine::command::Origination) -> Result<engine::command::Command, engine::refusal::Refusal> {
    engine::command::Command::new(origination, "a reason", loop {})
}
