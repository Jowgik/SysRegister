//! What one read may see.

use crate::grant::reach::Reach;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

/// What one read may see: the gate's cleared attributes and how far each reaches, and the units the agent owns or holds authority
/// over (`Memory::acts_for`), which a `Reach::Units` grant needs. Made only by the writer for a read, from its memory: a read of
/// one unit names that unit, a list names every unit it would list, so no listed unit escapes the reach that gates a single read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadScope {
    pub(super) opens: BTreeMap<Uuid, Reach>,
    pub(super) owns: BTreeSet<Uuid>,
}

impl ReadScope {
    /// The scope the gate cleared, `owns` being the units the agent owns or holds authority over.
    #[must_use]
    pub(crate) fn of(opens: BTreeMap<Uuid, Reach>, owns: BTreeSet<Uuid>) -> Self {
        Self { opens, owns }
    }

    /// The scope of every one of `attributes` over the whole wall.
    #[must_use]
    pub(crate) fn whole(attributes: BTreeSet<Uuid>) -> Self {
        Self { opens: attributes.into_iter().map(|attribute| (attribute, Reach::Wall)).collect(), owns: BTreeSet::new() }
    }

    /// Whether the agent holds a read grant at all.
    #[must_use]
    pub fn holds(&self) -> bool {
        !self.opens.is_empty()
    }
}
