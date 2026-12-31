//! Names every unit or node that blocks the move an act carries.

use crate::kind_rules::act_plan::{DataStep, Standing};
use crate::kind_rules::carried::Carried;
use crate::kind_rules::kinds::{JudgedUnder, WallKinds};
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::suggest::Suggestion;
use base::id::Uuid;

impl WallKinds {
    /// Every unit and node of the wall that blocks the move `carried` makes: the ones `carry` refuses it for, all of them and in the
    /// order of their ids, judged as the act `tx` at its time `time` would be. None for a project's declaring act, and none for a move
    /// no unit blocks.
    ///
    /// # Errors
    /// The rule of `WallKinds::moved`, when the move is refused
    /// before any unit is read.
    pub fn blocking(&self, carried: &Carried, tx: Uuid, time: i64, standing: &impl Standing) -> Result<Vec<Uuid>, Rule> {
        // Kinds asked with no word that `standing` keeps its counts under them: each count is made by reading the members.
        JudgedUnder::Other(self).blocking(carried, tx, time, standing)
    }
}

impl JudgedUnder<'_> {
    /// As `WallKinds::blocking`, of these kinds: the writer states those its memory holds in force. The move is asked alone, so it carries
    /// no data step.
    ///
    /// # Errors
    /// As `WallKinds::blocking`.
    pub(crate) fn blocking(&self, carried: &Carried, tx: Uuid, time: i64, standing: &impl Standing) -> Result<Vec<Uuid>, Rule> {
        Ok(self.suggesting(carried, tx, time, &DataStep::Absent, standing)?.iter().map(Suggestion::unit).collect())
    }
}
