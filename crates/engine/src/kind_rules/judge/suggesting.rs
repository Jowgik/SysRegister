//! Suggests the change that brings each blocker to the version moved to.

use crate::kind_rules::act_plan::Standing;
use crate::kind_rules::carried::{Act, Carried};
use crate::kind_rules::kinds::WallKinds;
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::suggest::Suggestion;
use base::id::Uuid;

impl WallKinds {
    /// What every unit and node that blocks the move `carried` makes breaks, and the change that brings each to the version moved to
    /// (`Suggestion`): one for each one `blocking` names, in the order of their ids, judged as the act `tx` at its time `time` would
    /// be, against `standing`: the wall as it stands, or as the move's own data step leaves it (`act_plan::Leaving`). None for a
    /// project's declaring act, and none for a move no unit blocks.
    ///
    /// # Errors
    /// As `blocking`.
    pub fn suggesting(&self, carried: &Carried, tx: Uuid, time: i64, standing: &impl Standing) -> Result<Vec<Suggestion>, Rule> {
        let row = carried.row(self.wall(), tx);
        match carried.act() {
            Act::Declared => Ok(Vec::new()),
            Act::Moved => self.moved_to(&row, standing, time).map(|(_after, found)| found),
        }
    }
}
