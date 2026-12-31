//! What the kinds of a wall mark as personal data.

use crate::kind_rules::kinds::WallKinds;
use base::id::Uuid;
use std::collections::BTreeSet;

/// What the kinds a wall holds mark as personal data, the one statement a stored command is sealed by (design.md section 10): the
/// sensitive attributes the facts are sealed by, and the kinds, which say which argument of a call becomes such a fact.
#[derive(Debug, Clone)]
pub struct Marks<'k> {
    pub(super) sensitive: BTreeSet<Uuid>,
    pub(super) kinds: &'k WallKinds,
}

impl<'k> Marks<'k> {
    /// The marks of `kinds`: every attribute a kind in force marks sensitive.
    #[must_use]
    pub fn of(kinds: &'k WallKinds) -> Self {
        Self { sensitive: kinds.sensitive_attributes(), kinds }
    }

    /// The marks of `kinds` read with `sensitive` as the attributes marked sensitive, for a record whose attributes are named apart
    /// from its kinds.
    #[must_use]
    pub const fn stating(sensitive: BTreeSet<Uuid>, kinds: &'k WallKinds) -> Self {
        Self { sensitive, kinds }
    }

    /// The attributes the kinds mark sensitive.
    #[must_use]
    pub(crate) const fn sensitive(&self) -> &BTreeSet<Uuid> {
        &self.sensitive
    }

    /// The kinds in force.
    #[must_use]
    pub(crate) const fn kinds(&self) -> &'k WallKinds {
        self.kinds
    }
}
