//! A version as it is stored.

use crate::refusal::Refusal;
use crate::version;
use base::id::Uuid;
use base::mark::{Lent, Read};
use base::time;
use std::marker::PhantomData;

/// A version of a unit as the store holds it: the row of a `Version` (`Version::row`), or read back (`stored`), when it is no
/// version a new one follows until `held` holds it to its chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionRow<M = Lent> {
    pub(super) wall: Uuid,
    pub(super) unit: Uuid,
    pub(super) version: i64,
    pub(super) tx: Uuid,
    pub(super) time: i64,
    pub(super) leaf: [u8; 32],
    pub(super) mark: PhantomData<M>,
}

impl VersionRow<Read> {
    /// A version row read back from the store, each part through its own parser. It is not yet held to its chain: `held`
    /// holds it, and the seal compares it with `remade`.
    ///
    /// # Errors
    /// `VersionBelowOne` when the number is below 1; the abstract unit's refusal of a time before 1970.
    pub fn stored(wall: Uuid, unit: Uuid, version: i64, tx: Uuid, time: i64, leaf: [u8; 32]) -> Result<Self, Refusal> {
        Ok(Self { wall, unit, version: version::parse(version)?, tx, time: time::parse(time)?, leaf, mark: PhantomData })
    }
}

impl<M> VersionRow<M> {
    /// The version as the store holds it once written: a read row, never lent again.
    #[must_use]
    pub const fn kept(&self) -> VersionRow<Read> {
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
