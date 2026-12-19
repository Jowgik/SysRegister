// expect: compiles
// Beside the wrong program: an act begun from a proven claim and its first act's transaction gives the trigger, which
// holds that transaction.
pub fn right<C: transaction::outcome::Cause, F: node::fact::Checked>(proven: trigger::Proven, first: transaction::Transaction<C>, entry: action::act::Entry<C>) -> Result<base::id::Uuid, action::refusal::Refusal> {
    let act = action::act::Act::<C, F>::begin(proven, Vec::new(), first, &[], base::fact::Facts::None, entry)?;
    Ok(act.trigger().transaction())
}
