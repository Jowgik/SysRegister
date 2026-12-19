//! Lists every attribute the kinds of a wall name.

use crate::kind_rules::kinds::held_kind::HeldKind;
use crate::kind_rules::kinds::wall_kinds::WallKinds;
use base::id::Uuid;
use std::collections::BTreeSet;

impl WallKinds {
    /// Every attribute the kinds in force name, one set across every kind: the attributes a read grant within no clause opens
    /// (the founding act's first agent's root read). A kind the wall holds contributes the attributes its body names.
    #[must_use]
    pub fn declared_attributes(&self) -> BTreeSet<Uuid> {
        self.in_force.values().flat_map(|kept| kept.held.named_attributes()).collect()
    }
}
