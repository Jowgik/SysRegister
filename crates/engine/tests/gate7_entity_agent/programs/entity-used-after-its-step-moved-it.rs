// expect: E0382 borrow of moved value: `entity`
// A kind is made by moving it through its makers (`then`, `with`, `ruled` take `self`): an entity used after a maker took it is a program that does not compile, so no half-made kind is read.
pub fn wrong(entity: unit::records::Entity) -> Result<bool, unit::refusal::Refusal> {
    let stepped = entity.then("open", "sold")?;
    Ok(entity.names_state("open") && stepped.names_state("sold"))
}
