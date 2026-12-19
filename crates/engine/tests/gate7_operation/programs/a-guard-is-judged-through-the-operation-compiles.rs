// expect: compiles
// Beside a-guard-is-judged-only-through-the-operation.rs: the guards are read, and judged, through the operation's own methods.
pub fn right(operation: &unit::operations::Operation, context: &operators::rule::Context<'_>) -> Result<usize, unit::refusal::Refusal> {
    operation.guarded(context)?;
    Ok(operation.guards().each().count())
}
