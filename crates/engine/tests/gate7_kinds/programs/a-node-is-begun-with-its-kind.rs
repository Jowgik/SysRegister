// expect: E0061 this function takes 5 arguments but 4 arguments were supplied
// Every unit has a kind (founder-rulings.md#atoms-and-units, 2026-11-17: "every unit must have a kind"), and a node is a unit of the node
// atom: a node begun with no kind is not a program: `Beginning::by` takes the node's `Under` (crates/node/src/link.rs:115).
pub fn wrong(wall: base::id::Uuid, tx: base::id::Uuid, first: &engine::command::Starting) -> node::link::Beginning {
    match node::link::Beginning::by(wall, tx, 0, first) {
        Ok(begun) => begun,
        Err(_refused) => loop {},
    }
}
