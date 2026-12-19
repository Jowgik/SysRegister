//! A unit whose leaf changed.

use base::id::Uuid;

/// What a changed unit gives its leaf: the unit's own hash, or the leaf node a stored path holds for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Given {
    /// The unit's current hash (its version chain's head): the tree hashes it into the leaf and holds it as the unit's.
    Unit([u8; 32]),
    /// The hash of the unit's leaf node as a stored path holds it (the node hashes the unit's hash, so the unit's hash is not
    /// given back by it): the leaf is this hash, and the tree holds no unit hash for it.
    StoredNode([u8; 32]),
}

/// A unit whose leaf changed: its id and what its leaf is given by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    pub(super) unit: Uuid,
    pub(super) given: Given,
}

impl Changed {
    /// The unit and the hash it now holds.
    #[must_use]
    pub const fn new(unit: Uuid, hash: [u8; 32]) -> Self {
        Self { unit, given: Given::Unit(hash) }
    }

    /// The unit and the hash of its leaf node as a stored path holds it. Only the verifier uses it, to go on from the node a
    /// commit stored where the unit's version is gone.
    #[must_use]
    pub const fn stored_node(unit: Uuid, node: [u8; 32]) -> Self {
        Self { unit, given: Given::StoredNode(node) }
    }

    /// The unit.
    #[must_use]
    pub const fn unit(&self) -> Uuid {
        self.unit
    }

    /// What its leaf is given by.
    #[must_use]
    pub fn given(&self) -> Given {
        self.given.clone()
    }
}
