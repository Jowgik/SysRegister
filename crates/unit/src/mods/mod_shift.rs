//! What a mod does to the kind version it names.

use crate::mods::change::Change;
use crate::mods::shifts::Shifts;
use crate::mods::unit_mod::Mod;
use crate::refusal::Refusal;
use crate::shelf::Version;
use std::collections::BTreeSet;

impl<B: Shifts> Mod<B> {
    /// What the mod does to `base`, the kind version it names.
    ///
    /// # Errors
    /// `ModKindWrong` when `base` is not the kind and version the mod modifies.
    pub fn shift(&self, base: &Version<B>) -> Result<BTreeSet<Change>, Refusal> {
        if *base.pinned() == self.kind { Ok(self.body.shift(base.body())) } else { Err(Refusal::ModKindWrong) }
    }
}
