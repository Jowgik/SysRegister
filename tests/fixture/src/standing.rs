//! A wall's standing that holds blocks only, for the judgment of a unit's mod against every block that contains the unit (design.md
//! 4: "the act that makes it is judged against every block that contains the unit").

use base::fact::Fact;
use base::id::Uuid;
use engine::kind_rules::act_plan::{AssertedBy, InMeasure, Pinning, Standing, Stated};
use engine::kind_rules::kinds::HeldKind;
use std::collections::{BTreeMap, BTreeSet};

/// A standing that holds the blocks `held` of each unit and nothing else.
#[derive(Debug, Clone)]
pub struct Blocks {
    pub held: BTreeMap<Uuid, Vec<Uuid>>,
}

impl Standing for Blocks {
    fn fact(&self, _unit: Uuid, _attribute: Uuid) -> Stated {
        Stated::NeverStated
    }

    fn facts_of(&self, _unit: Uuid) -> Vec<Fact> {
        Vec::new()
    }

    fn pin_of(&self, _unit: Uuid) -> Pinning {
        Pinning::UnknownUnit
    }

    fn nodes_pinned(&self, _kind: &str) -> BTreeMap<Uuid, BTreeSet<Uuid>> {
        BTreeMap::new()
    }

    fn units_pinned(&self, _kind: &str) -> Vec<Uuid> {
        Vec::new()
    }

    fn nodes_holding(&self, _unit: Uuid) -> BTreeSet<Uuid> {
        BTreeSet::new()
    }

    fn agent_of(&self, _unit: Uuid, _attribute: Uuid) -> AssertedBy {
        AssertedBy::NeverStated
    }

    fn holding_of(&self, _unit: Uuid, _measure: Uuid) -> InMeasure {
        InMeasure::NeverOpened
    }

    fn blocks_containing(&self, unit: Uuid) -> engine::kind_rules::act_plan::Blocks {
        engine::kind_rules::act_plan::Blocks::Containing(self.held.get(&unit).into_iter().flatten().copied().collect())
    }
}

/// A start of a unit at the version `base`, modded by `body`: the typed mod gives its kind, its version, its mod and its sides.
///
/// # Errors
/// The mod's refusal, or the start's.
pub fn modded(base: &unit::shelf::Version<unit::records::Entity>, body: unit::records::Entity) -> Result<engine::command::Starting, String> {
    engine::command::Starting::of_mod(&unit::mods::Mod::of(base, body).map_err(crate::outcome::shown)?).map_err(crate::outcome::shown)
}

/// The kinds of a wall that holds the versions `held`, the last of each kind in force.
///
/// # Errors
/// A version's declaration row refused, or the kinds' refusal of it.
pub fn kinds_of<B: unit::shelf::Body>(held: &[unit::shelf::Version<B>]) -> Result<engine::kind_rules::kinds::WallKinds, String> {
    let wall = base::id::issue();
    let mut kinds = engine::kind_rules::kinds::WallKinds::of(wall);
    for version in held {
        let row = engine::kind_rules::row::Declaration::of(wall, base::id::issue(), engine::kind_rules::kinds::Held::stored(B::CLASS.number(), version.name(), version.version(), &version.encoded()).map_err(crate::outcome::shown)?);
        kinds = kinds.declared(&row).map_err(crate::outcome::shown)?;
    }
    Ok(kinds)
}
