//! The hashes of the wall's tree.

use crate::refusal::Refusal;
use base::id::Uuid;
use base::leaf::{Domain, Field};

/// The hash of the leaf of the unit at `at` holding `hash`: its id and its hash, so the leaf names its own place.
pub(super) fn leaf_hash(at: u128, hash: [u8; 32]) -> Result<[u8; 32], Refusal> {
    Domain::TreeLeaf.leaf(&[Field::Id(Uuid::from_u128(at)), Field::Leaf(hash)]).map_err(Refusal::from)
}

/// The hash of the branch at `level` over `left` and `right`.
pub(super) fn node_hash(level: u32, left: [u8; 32], right: [u8; 32]) -> Result<[u8; 32], Refusal> {
    let level = i64::from(level);
    Domain::TreeNode.leaf(&[Field::Int(level), Field::Leaf(left), Field::Leaf(right)]).map_err(Refusal::from)
}

/// The hash of a tree with no unit: one empty leaf.
pub(super) fn empty_hash() -> Result<[u8; 32], Refusal> {
    Domain::TreeLeaf.leaf(&[Field::Absent]).map_err(Refusal::from)
}
