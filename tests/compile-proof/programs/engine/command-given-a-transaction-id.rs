// expect: E0061 takes 3 arguments but 4 arguments were supplied
// A transaction's identity is issued by the engine (founder-rulings.md#atoms-and-units) and its time by the wall's writer (founder-rulings.md#time):
// a command given a transaction id, or a time, by its caller is not a program.
pub fn wrong() -> Result<engine::command::Command, engine::refusal::Refusal> {
    engine::command::Command::new(loop {}, loop {}, loop {}, loop {})
}
