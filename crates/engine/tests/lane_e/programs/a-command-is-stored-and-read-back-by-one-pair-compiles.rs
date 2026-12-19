// expect: compiles
// design.md section 9: a command is stored whole and read back by one pair of functions.
pub fn round(command: &engine::command::Command) -> Result<engine::command::Command, engine::refusal::Refusal> {
    let put: Vec<u8> = engine::command::Command::encode(command)?;
    engine::command::Command::decode(&put)
}
