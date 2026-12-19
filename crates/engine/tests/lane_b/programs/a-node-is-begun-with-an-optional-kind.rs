// expect: E0308 mismatched types
// A stored command is read back into a node with its kind, never with an `Option` of one: `None` is no kind and is not a program.
pub fn wrong(wall: base::id::Uuid, tx: base::id::Uuid, first: node::member::Member) -> node::link::Beginning {
    match node::link::Beginning::restored(wall, tx, 0, first, &[], Vec::new(), None) {
        Ok(begun) => begun,
        Err(_refused) => loop {},
    }
}
