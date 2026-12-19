//! Judges the mod a unit's kind property carries.

use crate::kind_rules::act_plan::Standing;
use crate::kind_rules::judge::judged::Judged;
use crate::kind_rules::judge::mod_judged::ModJudged;
use crate::kind_rules::kinds::{Held, WallKinds};
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use unit::mods::Mod;

impl WallKinds {
    /// The mod the kind property `under` of the unit `unit` carries (founder-rulings.md, 2026-11-19, "do A": "in the unit's kind
    /// property: kind, version and the unit's mod together, in its start row"), judged by `Judged::of` against the version in force of the
    /// kind it names, its body read by that kind's own class; `ModJudged::NoMod` when the unit carries none. A mod is of the version in force: the
    /// kind modified is the one the unit is realized under, so a mod of another class or of another version is not a mod of it.
    ///
    /// # Errors
    /// `UnitOfNoKindInForce` when the wall holds no version of the kind; `Rule::Unit` with the mod's own refusal: `ClassUnknown`,
    /// `ClassMismatch` for a mod of another class than the kind in force, the class's refusal of a body that does not read,
    /// `Unsatisfiable` for a body no act could realize, or `ModKindWrong` for a mod of another version than the one in force.
    pub fn carried_mod(&self, unit: Uuid, under: &record::start::Under, standing: &impl Standing) -> Result<ModJudged, Rule> {
        match under.modding() {
            record::start::Modding::Modded(own) => Ok(ModJudged::Judged(self.judged_mod(unit, under, own, standing)?)),
            record::start::Modding::Unmodded => Ok(ModJudged::NoMod),
        }
    }

    /// The mod `own` the kind property `under` carries, judged as `carried_mod` describes: the one judgment of a mod that is there.
    ///
    /// # Errors
    /// As `carried_mod`.
    pub(super) fn judged_mod(&self, unit: Uuid, under: &record::start::Under, own: &record::start::Modded, standing: &impl Standing) -> Result<Judged, Rule> {
        let (class, name, version, body) = (own.class(), under.name(), under.version(), own.body());
        match self.in_force(name).ok_or(Rule::UnitOfNoKindInForce)? {
            Held::Agent(base) => Judged::read(Mod::stored(class, name, version, body), base, unit, standing),
            Held::Entity(base) => Judged::read(Mod::stored(class, name, version, body), base, unit, standing),
            Held::Membership(base) => Judged::read(Mod::stored(class, name, version, body), base, unit, standing),
            Held::Operation(base) => Judged::read(Mod::stored(class, name, version, body), base, unit, standing),
            Held::Transaction(base) => Judged::read(Mod::stored(class, name, version, body), base, unit, standing),
            Held::Trigger(_) => Err(Rule::UnitOfNoKindInForce),
        }
    }
}
