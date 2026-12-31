//! Suggests the change that brings each blocker to the version moved to.

use crate::kind_rules::act_plan::{DataStep, Standing};
use crate::kind_rules::carried::{Act, Carried};
use crate::kind_rules::kinds::JudgedUnder;
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::suggest::Suggestion;
use base::id::Uuid;

impl JudgedUnder<'_> {
    /// What every unit and node that blocks the move `carried` makes breaks, and the change that brings each to the version moved to
    /// (`Suggestion`): one for each one `blocking` names, in the order of their ids, judged as the act `tx` at its time `time` would
    /// be, against `standing`: the wall as it stands, or as the move's own data step, `step`, leaves it (`act_plan::Leaving`). None for a
    /// project's declaring act, and none for a move no unit blocks.
    ///
    /// # Errors
    /// As `blocking`.
    pub fn suggesting(&self, carried: &Carried, tx: Uuid, time: i64, step: &DataStep, standing: &impl Standing) -> Result<Vec<Suggestion>, Rule> {
        let row = carried.row(self.kinds().wall(), tx);
        match carried.act() {
            Act::Declared => Ok(Vec::new()),
            Act::Moved => self.moved_to(&row, step, standing, time).map(|moved| moved.blockers),
        }
    }
}
