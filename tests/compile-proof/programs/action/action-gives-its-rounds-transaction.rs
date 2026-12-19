// expect: compiles
// Beside the wrong program: an act begun with its transaction gives an action that holds that transaction.
pub fn right<C: transaction::outcome::Cause, F: node::fact::Checked>(
    trigger: trigger::Proven,
    transaction: transaction::Transaction<C>,
    entry: action::act::Entry<C>,
) -> Result<base::id::Uuid, action::refusal::Refusal> {
    let act = action::act::Act::<C, F>::begin(
        trigger,
        Vec::new(),
        transaction,
        &[],
        base::fact::Facts::None,
        entry,
    )?;
    Ok(act.action().transaction())
}
