//! What the audit of a wall found.

use super::held_unit::HeldUnit;
use super::tags::Tags;
use base::id::Uuid;
use base::mark::Read;
use record::state::VersionRow;
use std::collections::{BTreeMap, BTreeSet};

/// What the audit of a wall found: the units held out, and the last version row each of them has as stored, whose stated leaf
/// keeps the unit's place in the wall's root (the seal checks it; the row's content is never used).
#[derive(Debug)]
pub struct Audited {
    pub(super) held: BTreeMap<Uuid, HeldUnit>,
    pub(super) versions: Vec<VersionRow<Read>>,
    /// Whether any row failed its tag, as the scan found it (`Found::tags`), moved here whole.
    pub(super) tags: Tags,
    /// The acts that have a row failing its tag or the seal: memory reads none of their rows' order of refusals.
    pub(super) acts: BTreeSet<Uuid>,
}

impl Audited {
    /// The units held out, by their ids.
    #[must_use]
    pub const fn held(&self) -> &BTreeMap<Uuid, HeldUnit> {
        &self.held
    }

    /// The last version row of each held unit, as stored.
    #[must_use]
    pub fn versions(&self) -> &[VersionRow<Read>] {
        &self.versions
    }

    /// Whether any row failed its tag.
    #[must_use]
    pub fn tags(&self) -> Tags {
        self.tags.clone()
    }

    /// The acts that have a row failing its tag or the seal.
    #[must_use]
    pub const fn acts(&self) -> &BTreeSet<Uuid> {
        &self.acts
    }
}
