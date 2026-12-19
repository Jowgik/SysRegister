// expect: E0308 `?` operator has incompatible types
// Adversarial (2026-11-14): a node version read back is held to its chain only by `State::assemble`: a stored row is no last
// version a new one follows.
pub fn wrong(wall: base::id::Uuid, node: base::id::Uuid, tx: base::id::Uuid) -> Result<node::Last, node::refusal::Refusal> {
    Ok(node::Last::Was(node::VersionRow::stored(wall, node, 7, tx, 0, [0; 32])?))
}
