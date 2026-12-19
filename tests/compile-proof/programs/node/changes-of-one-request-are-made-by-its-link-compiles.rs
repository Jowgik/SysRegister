// expect: compiles
// The control of changes-of-two-requests-are-made-one and numbered-changes-leave-their-request: the act takes the changes
// `Linked::into_parts` makes of its one request, for its own wall and transaction.
pub fn right<F>(linked: node::link::Linked<F>, wall: base::id::Uuid, tx: base::id::Uuid) -> Result<node::change::Changes, node::refusal::Refusal> {
    Ok(linked.into_parts(wall, tx)?.changes().clone())
}
