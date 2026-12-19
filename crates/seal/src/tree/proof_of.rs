//! The making of a leaf's proof.

use super::levels::Tree;
use super::proof::Proof;
use crate::refusal::Refusal;

impl Tree {
    /// The inclusion proof of the leaf at `index`: its siblings from the bottom up, none where a node was carried up.
    ///
    /// # Errors
    /// `ProofIndexOutOfRange` when `index` is not below the tree's size.
    pub fn proof(&self, index: usize) -> Result<Proof, Refusal> {
        Proof::within(index, self.size)?;
        let mut path = Vec::new();
        let mut at = index;
        for level in &self.below {
            if let Some(sibling) = level.get(at ^ 1) {
                path.push(*sibling);
            }
            at /= 2;
        }
        Ok(Proof { index, size: self.size, path })
    }
}
