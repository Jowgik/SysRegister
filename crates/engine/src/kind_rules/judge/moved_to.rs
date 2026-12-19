//! Judges the move of a wall to a kind version.

use crate::kind_rules::act_plan::Standing;
use crate::kind_rules::kinds::WallKinds;
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::row::Declaration;
use crate::kind_rules::suggest::Suggestion;

impl WallKinds {
    /// The kinds once the wall moves to `row`, and every unit and node of the wall that blocks that move: the one judgment of a move,
    /// which `carry` refuses on and `blocking` names, at `time`, the move's own.
    ///
    /// # Errors
    /// The rule of `WallKinds::moved`; `UnitOfNoKindInForce` when the moved kinds hold no version of the row's name; the refusal of a
    /// state that cannot be read (`blockers`).
    pub(super) fn moved_to<M>(&self, row: &Declaration<M>, standing: &impl Standing, time: i64) -> Result<(Self, Vec<Suggestion>), Rule> {
        let after = self.moved(row)?;
        let held = after.in_force(row.name()).ok_or(Rule::UnitOfNoKindInForce)?;
        let found = self.blockers(held, row.name(), standing, time)?;
        Ok((after, found))
    }
}
