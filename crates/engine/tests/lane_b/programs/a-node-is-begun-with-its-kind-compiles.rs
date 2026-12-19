// expect: compiles
// The same begin with the kind it is realized under is a program.
pub fn right(wall: base::id::Uuid, tx: base::id::Uuid, first: &engine::command::Starting, under: record::start::Under) -> node::link::Beginning {
    match node::link::Beginning::by(wall, tx, 0, first, under) {
        Ok(begun) => begun,
        Err(_refused) => loop {},
    }
}
