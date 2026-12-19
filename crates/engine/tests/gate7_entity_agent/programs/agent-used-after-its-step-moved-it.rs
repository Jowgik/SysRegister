// expect: E0382 borrow of moved value: `agent`
// A kind is made by moving it through its makers (`then`, `with`, `ruled` take `self`): a kind used after a maker took it is a program that does not compile, so no half-made kind is read.
pub fn wrong(agent: unit::agent::Agent) -> Result<bool, unit::refusal::Refusal> {
    let stepped = agent.then("active", "suspended")?;
    Ok(agent.names_state("active") && stepped.names_state("suspended"))
}
