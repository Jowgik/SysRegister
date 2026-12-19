// expect: compiles
// Beside the two wrong programs of a cause on a node: the cause made by its maker with the node it aims at, and a match that names every case, the node among them.
pub fn right(node: base::id::Uuid, due: i64) -> Result<Option<base::id::Uuid>, trigger::refusal::Refusal> {
    let caused = trigger::source::Caused::new("a kind", 1, trigger::source::By::TimeOn { due, node })?;
    Ok(match caused.by() {
        trigger::source::By::Time(_due) => None,
        trigger::source::By::TimeOn { due: _due, node } => Some(node),
        trigger::source::By::Act(_act) => None,
        trigger::source::By::ActOn { .. } => None,
    })
}
