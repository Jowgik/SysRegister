//! The kinds of one class in one wall, each at the one version in force.

use crate::refusal::Refusal;
use crate::shelf::body::Body;
use crate::shelf::version::Version;
use base::id::Uuid;
use record::version;
use std::collections::BTreeMap;

/// The kinds of one class in one wall, each at the one version in force: a version declared replaces the one before it here,
/// and the one before it stays as it was wherever it is held. Made by `of` with none, by `declared` and by `restored`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shelf<B> {
    pub(super) wall: Uuid,
    pub(super) in_force: BTreeMap<String, Version<B>>,
}

impl<B: Body> Shelf<B> {
    /// The kinds of `wall`: none yet.
    #[must_use]
    pub const fn of(wall: Uuid) -> Self {
        Self { wall, in_force: BTreeMap::new() }
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The version in force of the kind named `name`, when the wall has declared it.
    #[must_use]
    pub fn in_force(&self, name: &str) -> Option<&Version<B>> {
        self.in_force.get(name)
    }

    /// Every kind of the class with a version in force, in the order of their names.
    pub fn each(&self) -> impl Iterator<Item = &Version<B>> {
        self.in_force.values()
    }

    /// How many kinds of the class have a version in force.
    #[must_use]
    pub fn len(&self) -> usize {
        self.in_force.len()
    }

    /// Whether no kind of the class has a version in force.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.in_force.is_empty()
    }

    /// The version of kind `name` the next declaration takes: 1 for a kind the wall has not declared, or the one after the one
    /// in force.
    ///
    /// # Errors
    /// `VersionOverflow` of the record unit when the version in force is the highest a number holds.
    pub fn next_of(&self, name: &str) -> Result<i64, Refusal> {
        Ok(version::next_after(self.in_force.get(name).map(|was| was.version()))?)
    }
}
