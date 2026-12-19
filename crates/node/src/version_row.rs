//! A version of a node as it is stored.

use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::{Lent, Read};
use base::time;
use record::version;
use std::marker::PhantomData;

/// A version of a node stored. Made by `State::following`, so its number is the last plus one and its leaf is the formula's;
/// one read back (`stored`) is no last version a new one follows until `State::assemble` holds it to its chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionRow<M = Lent> {
    pub(crate) wall: Uuid,
    pub(crate) node: Uuid,
    pub(crate) version: i64,
    pub(crate) tx: Uuid,
    pub(crate) time: i64,
    pub(crate) leaf: [u8; 32],
    pub(crate) mark: PhantomData<M>,
}

impl VersionRow<Read> {
    /// A node version read back from the store, its number and time through their own parsers. It is held to its chain by
    /// `State::assemble`.
    ///
    /// # Errors
    /// The version's refusal when the number is below 1; the abstract unit's refusal of a time before 1970.
    pub fn stored(wall: Uuid, node: Uuid, version: i64, tx: Uuid, time: i64, leaf: [u8; 32]) -> Result<Self, Refusal> {
        Ok(Self { wall, node, version: version::parse(version)?, tx, time: time::parse(time)?, leaf, mark: PhantomData })
    }
}

impl<M> VersionRow<M> {
    /// The version as the store holds it once written: a read row, never lent again.
    #[must_use]
    pub const fn kept(&self) -> VersionRow<Read> {
        VersionRow { wall: self.wall, node: self.node, version: self.version, tx: self.tx, time: self.time, leaf: self.leaf, mark: PhantomData }
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The node.
    #[must_use]
    pub const fn node(&self) -> Uuid {
        self.node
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

    /// The leaf of the node's chain at this version.
    #[must_use]
    pub const fn leaf(&self) -> [u8; 32] {
        self.leaf
    }
}
