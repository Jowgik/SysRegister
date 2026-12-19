// expect: E0061 this function takes 4 arguments but 3 arguments were supplied
// Every unit has a kind and the founding act is no exception: it starts the first agent under a kind and carries that kind's
// version, so a founding act of a first agent of no kind is not a program.
pub fn wrong(origination: trigger::claim::Signer, first: engine::command::Starting) -> Result<engine::command::Founding, engine::refusal::Refusal> {
    engine::command::Founding::new(origination, String::new(), first)
}
