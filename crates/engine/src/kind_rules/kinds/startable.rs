//! Makes the start of a unit from the kind the wall holds.

use crate::kind_rules::kinds::held_state::HeldState;
use crate::kind_rules::kinds::wall_kinds::WallKinds;
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use record::start::Under;

impl WallKinds {
    /// A start of the unit `unit` under the kind named `name` at `version`, as a body names it: the kind the wall holds gives the
    /// unit's two sides and the attribute its state is stated by, so no sides are chosen and no attribute is named by the caller. The
    /// id is the one the body's parse issued (`crate::body`). Whether the version is one the unit may be pinned to is the judge's, in
    /// the act's turn (`resolved`).
    ///
    /// # Errors
    /// `UnitOfNoKindInForce` for a name no version of which is in force, or that a project declared and never moved to; the same for a
    /// kind whose units are not started (an operation, a transaction, a trigger kind); the record unit's refusal of a name or a version
    /// a column does not hold.
    pub(crate) fn startable(&self, name: &str, version: i64, unit: Uuid) -> Result<crate::command::Starting, Rule> {
        let held = self.usable(name)?;
        let (state, _first) = held.start()?;
        let sides = held.start_sides()?;
        Ok(crate::command::Starting::restored(unit, sides, Under::of(name, version).map_err(Rule::from)?, state))
    }
}
