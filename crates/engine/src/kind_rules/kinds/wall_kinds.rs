//! Holds the latest version of each kind of one wall.

use crate::kind_rules::kinds::held::Held;
use crate::kind_rules::kinds::kept::Kept;
use crate::kind_rules::row::Projected;
use base::id::Uuid;
use std::collections::BTreeMap;
use unit::operations::{Chain, Operation};

/// The kinds of one wall: the latest version it holds of each name, and which of them its units may be started under.
///
/// A version comes into force for a wall only by its own move (`Act::Moved`); a project's declaring act (`Act::Declared`) records a
/// definition, the version a wall may move to, and holds no data there (design.md 4.7: "a wall of definitions with no business data").
/// `in_force` holds the latest version of each name, declared or moved, for the version a pin up to it is judged under and for the
/// version numbering, and with it the `Standing` of the name: whether a start or a change may resolve its unit's pin against it. A name
/// the wall moved to is usable, and, until the declaring act is written, so is the name that act declares, so the founding act starts
/// its first agent under the kind it carries; `settled` makes a declared name a definition. One map holds both, so a name's version
/// and its standing cannot part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WallKinds {
    pub(super) wall: Uuid,
    pub(super) project: Projected,
    pub(super) in_force: BTreeMap<String, Kept>,
}

impl WallKinds {
    /// The kinds of `wall` before any is declared, of no project yet: the first version the wall carries names it.
    #[must_use]
    pub const fn of(wall: Uuid) -> Self {
        Self { wall, project: Projected::Unstated, in_force: BTreeMap::new() }
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The latest version the wall holds of the kind named `name`, a project's declaration or a wall's move, when it holds one.
    #[must_use]
    pub fn in_force(&self, name: &str) -> Option<&Held> {
        self.in_force.get(name).map(|kept| &kept.held)
    }

    /// The operation kind `operation` with every operation kind its calls reach, each the version in force here.
    ///
    /// # Errors
    /// The refusal of `Chain::of`: a kind not held, a cycle, a depth over the limit, a call that does not fit the kind it calls.
    pub(crate) fn chain_of<'k>(&'k self, operation: &'k Operation) -> Result<Chain<'k>, unit::refusal::Refusal> {
        Chain::of(operation, |name| match self.in_force(name) {
            Some(Held::Operation(held)) => Some(held.body()),
            Some(Held::Agent(_) | Held::Entity(_) | Held::Membership(_) | Held::Transaction(_) | Held::Trigger(_)) | None => None,
        })
    }

    /// The version in force of every kind, in the order of their names.
    pub(crate) fn each(&self) -> impl Iterator<Item = &Held> {
        self.in_force.values().map(|kept| &kept.held)
    }

    /// How many kinds have a version in force.
    #[must_use]
    pub fn len(&self) -> usize {
        self.in_force.len()
    }

    /// Whether no kind has a version in force.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.in_force.is_empty()
    }
}
