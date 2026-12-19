//! The root of a tree that keeps no level.

use super::hashes::{leaf_hash, node_hash};
use super::levels::Tree;
use crate::leaves::Leaves;
use crate::refusal::Refusal;

impl Tree {
    /// The size and root of the tree over `leaves`, making each level only to make the next and keeping none: the seal needs
    /// a table's root, not the levels a proof reads, so no level is held past the one that makes the next.
    ///
    /// # Errors
    /// `CountBeyondRange` for a list too long to count; the abstract unit's refusal from the hash.
    pub fn root_of(leaves: &Leaves) -> Result<(i64, [u8; 32]), Refusal> {
        let size = leaves.count()?;
        let mut level: Vec<[u8; 32]> = Vec::with_capacity(leaves.length()?);
        for leaf in leaves.iter() {
            level.push(leaf_hash(*leaf)?);
        }
        while level.len() > 1 {
            let mut above: Vec<[u8; 32]> = Vec::with_capacity(level.len().div_ceil(2));
            let mut nodes = level.iter();
            while let Some(left) = nodes.next() {
                match nodes.next() {
                    Some(right) => above.push(node_hash(*left, *right)?),
                    None => above.push(*left),
                }
            }
            level = above;
        }
        let root = level.first().copied().ok_or(Refusal::CountBeyondRange)?;
        Ok((size, root))
    }
}
