//! Refuses a carried mod that changes nothing of its kind.

use crate::kind_rules::act_plan::Standing;
use crate::kind_rules::judge::mod_judged::ModJudged;
use crate::kind_rules::judge::unmodded::Unmodded;
use crate::kind_rules::kinds::WallKinds;
use base::id::Uuid;

impl WallKinds {
    /// The mod the kind property `under` of the unit `unit` carries, judged as `carried_mod` judges it, and refused `ChangesNothing` when it
    /// adds, tightens and loosens nothing: no act writes nothing, so a mod that changes nothing of its kind is no mod (the 2026-11-14 ruling:
    /// "a restatement of a fact whose value has not changed stays refused with JG512, and writes no version"). It serves a unit's start
    /// and a node's beginning alike, for a node is a unit of its atom and carries a mod like any unit ("all above atom takes mode").
    ///
    /// # Errors
    /// `Unmodded::Rule` with the cause of `carried_mod`, or `Unmodded::Mod(ChangesNothing)`.
    pub fn mod_of(&self, unit: Uuid, under: &record::start::Under, standing: &impl Standing) -> Result<ModJudged, Unmodded> {
        match self.carried_mod(unit, under, standing).map_err(Unmodded::Rule)? {
            ModJudged::Judged(judged) => Ok(ModJudged::Judged(judged.changing()?)),
            ModJudged::NoMod => Ok(ModJudged::NoMod),
        }
    }
}
