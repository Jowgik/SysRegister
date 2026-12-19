//! The two hashes of a table's tree.

use crate::refusal::Refusal;
use base::leaf::{Domain, Field};

pub(super) fn leaf_hash(leaf: [u8; 32]) -> Result<[u8; 32], Refusal> {
    Domain::TreeLeaf.leaf(&[Field::Leaf(leaf)]).map_err(Refusal::from)
}

pub(super) fn node_hash(left: [u8; 32], right: [u8; 32]) -> Result<[u8; 32], Refusal> {
    Domain::TreeNode.leaf(&[Field::Leaf(left), Field::Leaf(right)]).map_err(Refusal::from)
}
