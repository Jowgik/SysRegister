//! Gives the kinds a wall holds once its act carries a kind version.

use crate::kind_rules::act_plan::{DataStep, Standing};
use crate::kind_rules::carried::{Act, Carried};
use crate::kind_rules::kinds::{JudgedUnder, WallKinds};
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;

impl WallKinds {
    /// The kinds a wall holds once its act `tx`, at its time `time`, carries `carried`, or the cause that refuses the act. A project's
    /// declaring act must carry the next version of its kind (`WallKinds::declared`). A wall's move may carry any version above the one
    /// it holds, so a wall skips versions ("if all of the versions are expand only, then moving directly to v3 is ok",
    /// founder-rulings.md, 2026-11-18), and is refused with `MoveBreaksUnit` while any unit of the wall breaks the version it moves to,
    /// whichever versions lie between ("even a removal must be compatible"). The units that block are `blocking`.
    ///
    /// What the move proves of its source: the version it carries, whole, its order against the wall's kinds, and the project's act that
    /// declared it. A move of another project's version carries that act as the project's wall sealed it (`Carried::moved`), and the
    /// wall verifies it alone, against the sealer's key (founder, 2026-11-20, "build b"; design.md 4.7: "which holds the whole version,
    /// so each wall verifies alone"): a move naming a project that declared nothing, or a version its act did not declare, is refused
    /// before any kind is read (`Carried::traced`). A wall that is its own project holds the version it declared, so its own move
    /// (`Carried::moved_own`) carries no other wall's act and is held only to naming that wall. No other wall is read (design.md
    /// section 8: "Walls share no data").
    ///
    /// # Errors
    /// `InnerKindNotDeclared` for a nested kind whose inner kind the wall does not hold (`inner_held`); the refusal of a call an operation
    /// kind makes that the kinds held once the act applies cannot expand (`chained`); the rule of
    /// `WallKinds::declared` or `WallKinds::moved`, for a rollback's declaration the refusals of `Carried::redeclares`, `MoveBreaksUnit`, `DeclaringActAbsent` for a wall's own move that
    /// names another wall, or for a move of another wall's version the refusals of `Carried::traced`.
    pub fn carry(&self, carried: &Carried, tx: Uuid, time: i64, standing: &impl Standing, sealer: &ed25519_dalek::VerifyingKey) -> Result<Self, Rule> {
        // Kinds asked with no word that `standing` keeps its counts under them: each count is made by reading the members. The move is
        // asked with no act, so it carries no data step.
        JudgedUnder::Other(self).carry(carried, tx, time, &DataStep::Absent, standing, sealer)
    }
}

impl JudgedUnder<'_> {
    /// As `WallKinds::carry`, of these kinds: the writer states those its memory holds in force, and `step`, the data step the act of the
    /// move carries, whose units alone the rules of the version moved to judge here.
    ///
    /// # Errors
    /// As `WallKinds::carry`.
    pub(crate) fn carry(&self, carried: &Carried, tx: Uuid, time: i64, step: &DataStep, standing: &impl Standing, sealer: &ed25519_dalek::VerifyingKey) -> Result<WallKinds, Rule> {
        let kinds = self.kinds();
        let row = carried.row(kinds.wall(), tx);
        kinds.inner_held(&row)?;
        match carried.act() {
            Act::Declared => {
                // A rollback's declaration is held to the version it says it restores, by the sealed act it carries.
                carried.redeclares(sealer)?;
                kinds.declared(&row)?.chained(&row)
            }
            Act::Moved => {
                // A wall that is its own project holds the version it moves to, so it needs no other wall's declaring act; any other
                // move must carry one, sealed by the sealer, and is proved by it alone (design.md 4.7: "each wall verifies alone").
                if carried.own() {
                    if carried.project() != kinds.wall() {
                        return Err(Rule::DeclaringActAbsent);
                    }
                } else {
                    carried.traced(sealer)?;
                }
                let moved = self.moved_to(&row, step, standing, time)?;
                if moved.blockers.is_empty() { moved.after.chained(&row) } else { Err(Rule::MoveBreaksUnit) }
            }
        }
    }
}
