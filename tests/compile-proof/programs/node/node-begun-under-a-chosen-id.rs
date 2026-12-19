// expect: E0061 this function takes 7 arguments but 4 arguments were supplied
// design.md section 3: a node a request begins takes the id its wall, its transaction and its position give (`link::derived`),
// never one a caller chose. No maker of a `Beginning` takes an id: a stored command gives back the wall, the transaction and
// the position, and the id is derived again from them.
pub fn wrong(chosen: base::id::Uuid, first: node::member::Member) -> Result<node::link::Beginning, node::refusal::Refusal> {
    node::link::Beginning::restored(chosen, first, &[], Vec::new())
}
