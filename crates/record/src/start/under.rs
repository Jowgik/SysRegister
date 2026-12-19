//! What a unit is realized under.

use super::modded::Modded;
use super::modding::Modding;
use super::pinned::Pinned;
use crate::refusal::Refusal;
use base::leaf::Field;

/// What a unit is realized under, a property of the unit held once in its start row and covered by its hash (design.md section 4:
/// "a kind is a property of its instance"; 4.7: "a unit's hash covers the kind and version it holds"; founder: "kind in unit's
/// property"): the name of its kind, the version of it and the unit's own mod of it, when it has one (founder-rulings.md,
/// 2026-11-19, "do A": "in the unit's kind property: kind, version and the unit's mod together, in its start row"). The atom holds
/// texts and numbers and knows no kind of any class.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Under {
    pub(super) pinned: Pinned,
    pub(super) modding: Modding,
}

impl Under {
    /// The kind named `name`, at version `version`, with no mod.
    ///
    /// # Errors
    /// The abstract unit's refusal of a name a text column does not hold; `VersionBelowOne` for a version below 1.
    pub fn of(name: &str, version: i64) -> Result<Self, Refusal> {
        Self::realized(name, version, Modding::Unmodded)
    }

    /// The kind named `name`, at version `version`, modded by the unit's own `modded`.
    ///
    /// # Errors
    /// As `of`.
    pub fn modded(name: &str, version: i64, modded: Modded) -> Result<Self, Refusal> {
        Self::realized(name, version, Modding::Modded(modded))
    }

    /// The one body of both doors: the kind through its one parser (`Pinned::of`).
    fn realized(name: &str, version: i64, modding: Modding) -> Result<Self, Refusal> {
        Ok(Self { pinned: Pinned::of(name, version)?, modding })
    }

    /// Whether the unit carries its own mod of the kind, and which.
    #[must_use]
    pub const fn modding(&self) -> &Modding {
        &self.modding
    }

    /// The kind, named at its version.
    #[must_use]
    pub const fn pinned(&self) -> &Pinned {
        &self.pinned
    }

    /// The kind's name.
    #[must_use]
    pub fn name(&self) -> &str {
        self.pinned.name()
    }

    /// The version of the kind.
    #[must_use]
    pub const fn version(&self) -> i64 {
        self.pinned.version()
    }

    /// The two fields a leaf holds for the kind a unit is realized under (`Pinned::fields`).
    #[must_use]
    pub fn fields(&self) -> [Field<'_>; 2] {
        self.pinned.fields()
    }
}
