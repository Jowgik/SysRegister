// expect: compiles
// The control of node-begun-under-a-chosen-id: a node is begun by its first member under the id its wall, transaction and
// position give, and a stored command gives the same node back from those three.
pub fn right(wall: base::id::Uuid, tx: base::id::Uuid, first: &record::start::Start, under: record::start::Under) -> Result<(node::link::Beginning, node::link::Beginning), node::refusal::Refusal> {
    let begun = node::link::Beginning::by(wall, tx, 0, first, under.clone())?;
    let stored = node::link::Beginning::restored(begun.wall(), begun.tx(), begun.position(), node::member::Member::Record(first.unit()), &[], Vec::new(), under)?;
    Ok((begun, stored))
}
