//! The membership changes of one transaction.

use super::membership::Change;
use base::id::Uuid;
use base::mark::Lent;

/// The membership changes of one transaction, numbered from 1, each membership once, with the leaf of all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changes<M = Lent> {
    pub(super) wall: Uuid,
    pub(super) transaction: Uuid,
    pub(super) items: Vec<Change<M>>,
}

impl Changes {
    /// No change.
    #[must_use]
    pub const fn none(wall: Uuid, transaction: Uuid) -> Self {
        Self { wall, transaction, items: Vec::new() }
    }
}

impl<M> Changes<M> {
    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The transaction.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.transaction
    }

    /// The changes, in line order.
    #[must_use]
    pub fn as_slice(&self) -> &[Change<M>] {
        &self.items
    }
}
