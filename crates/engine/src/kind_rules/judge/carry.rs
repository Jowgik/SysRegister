//! Gives the kinds a wall holds once its act carries a kind version.

use crate::kind_rules::act_plan::Standing;
use crate::kind_rules::carried::{Act, Carried};
use crate::kind_rules::kinds::WallKinds;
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
    /// The rule of `WallKinds::declared` or `WallKinds::moved`, `MoveBreaksUnit`, `DeclaringActAbsent` for a wall's own move that
    /// names another wall, or for a move of another wall's version the refusals of `Carried::traced`.
    pub fn carry(&self, carried: &Carried, tx: Uuid, time: i64, standing: &impl Standing, sealer: &ed25519_dalek::VerifyingKey) -> Result<Self, Rule> {
        let row = carried.row(self.wall(), tx);
        match carried.act() {
            Act::Declared => self.declared(&row),
            Act::Moved => {
                // A wall that is its own project holds the version it moves to, so it needs no other wall's declaring act; any other
                // move must carry one, sealed by the sealer, and is proved by it alone (design.md 4.7: "each wall verifies alone").
                if carried.own() {
                    if carried.project() != self.wall() {
                        return Err(Rule::DeclaringActAbsent);
                    }
                } else {
                    carried.traced(sealer)?;
                }
                let (after, found) = self.moved_to(&row, standing, time)?;
                if found.is_empty() { Ok(after) } else { Err(Rule::MoveBreaksUnit) }
            }
        }
    }
}
