//! A version held to its chain.

use super::version_row::VersionRow;
use base::id::Uuid;
use std::marker::PhantomData;

/// A version of a unit held to its chain: made by `VersionRow::following` after the unit's last version, or a stored row made
/// again by `VersionRow::held` from the version before it, itself held, and its own changes. The only version a new one
/// follows; its row is what the store writes (`row`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub(super) wall: Uuid,
    pub(super) unit: Uuid,
    pub(super) version: i64,
    pub(super) tx: Uuid,
    pub(super) time: i64,
    pub(super) leaf: [u8; 32],
}

impl Version {
    /// The version's row, as the store writes it.
    #[must_use]
    pub const fn row(&self) -> VersionRow {
        VersionRow { wall: self.wall, unit: self.unit, version: self.version, tx: self.tx, time: self.time, leaf: self.leaf, mark: PhantomData }
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The unit.
    #[must_use]
    pub const fn unit(&self) -> Uuid {
        self.unit
    }

    /// The version.
    #[must_use]
    pub const fn version(&self) -> i64 {
        self.version
    }

    /// The transaction that made it.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// When it was made.
    #[must_use]
    pub const fn time(&self) -> i64 {
        self.time
    }

    /// The leaf of the unit's chain at this version.
    #[must_use]
    pub const fn leaf(&self) -> [u8; 32] {
        self.leaf
    }
}
