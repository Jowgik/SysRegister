//! The version of a unit an act read before it asked.

use base::id::Uuid;
use base::mark::Read;
use record::state::VersionRow;

/// A unit's version an act read before it asked (docs/design.md section 2: "an act names what it reads and writes"; section 6,
/// step 2: "collect the read and write sets"): the wall, the unit and the version number of a `VersionRow` the caller was given
/// by an outcome or a read. It is made only from that row, so no bare number is named and the unit cannot be mistaken for
/// another. The writer holds the act to it in its turn: the act is refused, writing nothing, when the unit is no longer at that
/// version (`ReadRefusal::Moved`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub(super) wall: Uuid,
    pub(super) unit: Uuid,
    pub(super) version: i64,
}

impl Reading {
    /// The reading of the version `row` holds.
    #[must_use]
    pub const fn of(row: &VersionRow<Read>) -> Self {
        Self { wall: row.wall(), unit: row.unit(), version: row.version() }
    }

    /// The wall the version was read on.
    pub(crate) const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The unit read.
    pub(crate) const fn unit(&self) -> Uuid {
        self.unit
    }

    /// The version read.
    pub(crate) const fn version(&self) -> i64 {
        self.version
    }
}
