//! The current row of a node.

use crate::refusal::Refusal;
use crate::version_row::VersionRow;
use base::id::Uuid;
use base::mark::{Lent, Read};
use record::version;
use std::marker::PhantomData;

/// The current row of a node: its last version and that version's leaf, written by the engine in the database transaction
/// that writes the version (founder-rulings.md#state, "A copy of state is written only by the engine"). Its key names a
/// version with its own leaf, so it cannot name a leaf no version has. Made only from a `State`, or read back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Current<M = Lent> {
    pub(crate) wall: Uuid,
    pub(crate) node: Uuid,
    pub(crate) version: i64,
    pub(crate) tx: Uuid,
    pub(crate) leaf: [u8; 32],
    pub(crate) mark: PhantomData<M>,
}

impl Current<Read> {
    /// A node's current row read back from the store, its version through its own parser.
    ///
    /// # Errors
    /// The version's refusal when the number is below 1.
    pub fn stored(wall: Uuid, node: Uuid, version: i64, tx: Uuid, leaf: [u8; 32]) -> Result<Self, Refusal> {
        Ok(Self { wall, node, version: version::parse(version)?, tx, leaf, mark: PhantomData })
    }
}

impl<M> Current<M> {
    /// The row as the store holds it once written: a read row, never lent again.
    #[must_use]
    pub const fn kept(&self) -> Current<Read> {
        Current { wall: self.wall, node: self.node, version: self.version, tx: self.tx, leaf: self.leaf, mark: PhantomData }
    }

    /// The transaction that wrote the version this row names: the key the seal covers it by.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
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

    /// The last version.
    #[must_use]
    pub const fn version(&self) -> i64 {
        self.version
    }

    /// The last version's leaf.
    #[must_use]
    pub const fn leaf(&self) -> [u8; 32] {
        self.leaf
    }

    /// Whether this current row is the one `last`, the node's last version as its history holds it, makes: the SSOT
    /// check of the copy.
    #[must_use]
    pub fn is_of<N>(&self, last: &VersionRow<N>) -> bool {
        self.wall == last.wall && self.node == last.node && self.version == last.version && self.tx == last.tx && self.leaf == last.leaf
    }
}
