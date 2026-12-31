//! The platform wall's moves to the kinds in force when it holds earlier versions of them (ADR 0011, ADR 0017).

use super::declarations::{declarations, product_declarations};
use super::wall::Platform;
use crate::Opened;
use contract::refusal::Refusal;
use engine::kind_rules::carried::Carried;
use engine::kind_rules::kinds::HeldKind;
use engine::refusal::Refusal as EngineRefusal;
use engine::walls::Walls;

/// The reason of the operator's move to the Product kind in force (ADR 0011, ADR 0017, ADR 0023).
pub(super) const CLOSES: &str = "moves to the Product kind that closes, is stopped, is restored and states its plan";

/// The reason of the operator's move to the Sandbox kind in force.
pub(super) const REMOVES: &str = "moves to the Sandbox kind that is removed";

impl Platform {
    /// The platform wall `opened` moved to the Product and the Sandbox kind in force, each when the wall holds an earlier version of it: a
    /// wall founded before ADR 0011, ADR 0017 or ADR 0023 takes the version in force by its own move (design.md 4.7), read from the versions
    /// its own acts carried, after it declares the attributes that version adds (`attributes_taken`). A wall that holds it already is left
    /// as it is.
    ///
    /// # Errors
    /// `KindUnknown` when the wall holds no version of one of them, or a later one than this front knows; the refusals of the read and
    /// of each act.
    pub(super) async fn latest_taken(&self, live: &Walls, opened: &Opened) -> Result<(), Refusal> {
        let wall = opened.writer.wall();
        let held = crate::reading::carriages_of(live, opened).await?.in_force(wall)?;
        for (latest, added, reason) in [(&self.kinds.product, product_declarations()?, CLOSES), (&self.kinds.sandbox, Vec::new(), REMOVES)] {
            match held.in_force(latest.name()).map(HeldKind::version) {
                Some(version) if version == latest.version() => {}
                Some(version) if version < latest.version() => {
                    self.attributes_taken(live, opened, latest.name(), added).await?;
                    let carried = Carried::moved_own(wall, latest, &declarations()?).map_err(EngineRefusal::Carry)?;
                    let _moved = Refusal::applied(&opened.writer.apply(self.moving(reason, &carried)?).await?)?;
                }
                Some(_later) => return Err(Refusal::KindUnknown),
                None => return Err(Refusal::KindUnknown),
            }
        }
        Ok(())
    }
}
