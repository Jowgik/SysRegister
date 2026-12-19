// expect: E0308 mismatched types
// A node version follows the last version the engine read of its chain (`Last`), never a version number of a caller's own.
pub fn wrong<F: node::fact::Checked>(
    header: &node::Header,
    last: i64,
    wall: base::id::Uuid,
    tx: base::id::Uuid,
    time: i64,
) -> Result<node::State<F>, node::refusal::Refusal> {
    node::State::following(header, last, wall, tx, time, Vec::new())
}
