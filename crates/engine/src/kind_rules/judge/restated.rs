//! Judges a mod stated for a unit after its start.

use crate::kind_rules::act_plan::{Pinning, Standing, Stated, modding};
use crate::kind_rules::judge::judged::Judged;
use crate::kind_rules::judge::unmodded::Unmodded;
use crate::kind_rules::kinds::{HeldState, StateOf, WallKinds};
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use unit::mods::ModRefusal;

impl WallKinds {
    /// A mod `modded` stated for a unit or node `unit` after its start, judged: the unit's kind property is held once in its start row and
    /// never edited, so the mod is of the kind and version the unit is realized under (`Standing::pin_of`), judged as `mod_of` judges a
    /// mod at a start, against the version in force and every block that contains the unit, and the unit must stand in a state the mod
    /// names, for a mod that left the unit in a state it does not name would hold the unit to a kind its state breaks. The history is
    /// kept by the caller: this reads and writes nothing, and the unit's earlier mod stays in its record.
    ///
    /// # Errors
    /// `UnitWithoutKind` for a unit that states no kind property, the base refusal of the kind's name, whole, the causes of `mod_of`, a
    /// state stated in a value that is no text (`NodeStateUnreadable`), or `Unmodded::Mod(BreaksUnit)`.
    pub fn restated(&self, unit: Uuid, modded: &record::start::Modded, standing: &impl Standing) -> Result<Judged, Unmodded> {
        let pin = match standing.pin_of(unit) {
            Pinning::Under(pin) => pin,
            Pinning::GrantNode | Pinning::UnknownUnit => return Err(Unmodded::Rule(Rule::UnitWithoutKind)),
        };
        let under = record::start::Under::modded(pin.name(), pin.version(), modded.clone()).map_err(|refusal| Unmodded::Rule(Rule::from(refusal)))?;
        let judged = self.judged_mod(unit, &under, modded, standing).map_err(Unmodded::Rule)?.changing()?;
        let in_force = self.in_force(pin.name()).ok_or(Unmodded::Rule(Rule::UnitOfNoKindInForce))?;
        let held = modding(&under, in_force).map_err(Unmodded::Rule)?;
        // A unit of a kind with no state stands in none, so no state of it can break the mod; a unit of a kind with one states it from
        // its start, so one that holds none is unreadable, never passed.
        if let StateOf::By(attribute) = held.state() {
            let state = match standing.fact(unit, attribute) {
                Stated::Holds(value) => value,
                Stated::NeverStated | Stated::TakenBack | Stated::Sealed(..) => return Err(Unmodded::Rule(Rule::NodeStateUnreadable)),
            };
            let stated = state.text_or(Unmodded::Rule(Rule::NodeStateUnreadable))?;
            if !held.names_state(stated) {
                return Err(Unmodded::Mod(ModRefusal::BreaksUnit));
            }
        }
        Ok(judged)
    }
}
