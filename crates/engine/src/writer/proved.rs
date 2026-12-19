//! Proves a command's trigger from the check made where it arrived.

use crate::command::Command;
use crate::declaration::fact::CheckedFacts;
use trigger::Proven;
use trigger::claim::Checked;
use trigger::key::KeySet;
use trigger::refusal::Refusal as TriggerRefusal;

impl Command {
    /// The trigger of this command proven from the check made where it arrived: held to the keys of the wall and the time the writer
    /// decides at, and the action it names to the action of the operation the command calls under `kinds`.
    ///
    /// # Errors
    /// The refusals of `Checked::verify`; `ActionNotOperation` when the action is not the operation's.
    pub(super) fn proved(&self, checked: &Checked, keys: &KeySet, at: i64, facts: CheckedFacts, kinds: &crate::kind_rules::kinds::WallKinds) -> Result<Proven, TriggerRefusal> {
        self.content().called_under(kinds).holds(checked.verify(keys, at, facts.into())?)
    }
}
