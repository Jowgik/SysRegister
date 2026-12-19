//! Holds a unit's mod judged against the kind version it modifies.

use crate::kind_rules::act_plan::{Blocks, Standing};
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use std::collections::BTreeSet;
use unit::mods::{Change, Mod, Shifts};
use unit::shelf::Version;

/// A unit's mod judged: what it does to the kind version it modifies, and the blocks the wall holds that contain the unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    shift: BTreeSet<Change>,
    blocks: Blocks,
}

impl Judged {
    /// What the mod does to its kind: add, tighten, loosen, or none.
    #[must_use]
    pub const fn shift(&self) -> &BTreeSet<Change> {
        &self.shift
    }

    /// The blocks that contain the unit, each one the mod is judged against. The wall builds none today: blocks are not designed
    /// (design.md 4, Block: "Not designed"), so `Standing::blocks_containing` answers `Blocks::NotBuilt` and a mod meets no block's
    /// rules. When a block is held, it is named here and no other function of this file changes.
    #[must_use]
    pub const fn blocks(&self) -> &Blocks {
        &self.blocks
    }
}

impl Judged {
    /// The mod `made` of the unit `unit`, judged: its shift against `base`, the version of the kind it modifies, read by the class's
    /// own `Shifts`, and every block that contains the unit, asked of `standing` (design.md 4: "the act that makes it is judged against
    /// every block that contains the unit"). The one door for the judgment of a mod; `WallKinds::carried_mod` reads a unit's mod from
    /// its kind property and brings it here.
    ///
    /// # Errors
    /// `Rule::Unit(ModKindWrong)` when `base` is not the kind and version the mod modifies.
    pub fn of<B: Shifts>(made: &Mod<B>, base: &Version<B>, unit: Uuid, standing: &impl Standing) -> Result<Self, Rule> {
        let shift = made.shift(base).map_err(Rule::Unit)?;
        Ok(Self { shift, blocks: standing.blocks_containing(unit) })
    }

    /// The mod `read`, read by the class of `base`, judged by `of`.
    pub(super) fn read<B: Shifts>(read: Result<Mod<B>, unit::refusal::Refusal>, base: &Version<B>, unit: Uuid, standing: &impl Standing) -> Result<Self, Rule> {
        Self::of(&read.map_err(Rule::Unit)?, base, unit, standing)
    }
}
