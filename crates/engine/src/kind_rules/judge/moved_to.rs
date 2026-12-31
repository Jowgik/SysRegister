//! Judges the move of a wall to a kind version.

use crate::kind_rules::act_plan::{DataStep, Standing};
use crate::kind_rules::kinds::{JudgedUnder, WallKinds};
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::row::Declaration;
use crate::kind_rules::suggest::Suggestion;

/// What a wall's move to a kind version comes to.
#[derive(Debug)]
pub struct Moved {
    /// The kinds once the wall moves.
    pub(super) after: WallKinds,
    /// Every unit and node that blocks the move, with the change that brings each to the version moved to.
    pub(super) blockers: Vec<Suggestion>,
}

impl JudgedUnder<'_> {
    /// These kinds once the wall moves to `row`, and every unit and node of the wall that blocks that move: the one judgment of a move,
    /// which `carry` refuses on and `blocking` names, at `time`, the move's own, with `step` the data step its act carries.
    ///
    /// # Errors
    /// The rule of `WallKinds::moved`; `UnitOfNoKindInForce` when the moved kinds hold no version of the row's name; the refusal of a
    /// state that cannot be read (`blockers`).
    pub(super) fn moved_to<M>(&self, row: &Declaration<M>, step: &DataStep, standing: &impl Standing, time: i64) -> Result<Moved, Rule> {
        let after = self.kinds().moved(row)?;
        let held = after.in_force(row.name()).ok_or(Rule::UnitOfNoKindInForce)?;
        let blockers = self.blockers(held, row.name(), step, standing, time)?;
        Ok(Moved { after, blockers })
    }
}
