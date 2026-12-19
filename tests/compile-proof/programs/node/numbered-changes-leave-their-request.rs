// expect: E0308 mismatched types
// design.md section 3: the changes a request's roster numbered never leave the node crate; `Linked::into_parts` gives the act
// the changes made of them, so no caller holds the numbered changes of a request to join them with another's.
pub fn wrong<F>(linked: node::link::Linked<F>, wall: base::id::Uuid, tx: base::id::Uuid) -> Result<Vec<node::change::Numbered>, node::refusal::Refusal> {
    Ok(linked.into_parts(wall, tx)?.changes().clone())
}
