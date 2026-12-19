//! The walk that checks a proof.

use super::hashes::{leaf_hash, node_hash};
use super::proof::Proof;
use crate::count;
use crate::refusal::Refusal;

impl Proof {
    /// Whether `leaf`, at this proof's place in a tree of this proof's size, hashes up to `root` (RFC 9162, section
    /// 2.1.3.2).
    ///
    /// # Errors
    /// `ProofPathLength` when the path is shorter or longer than the size and place need; `ProofDoesNotReachRoot` when
    /// the path leads to another root.
    pub fn verify(&self, leaf: [u8; 32], root: [u8; 32]) -> Result<(), Refusal> {
        let mut at = self.index;
        let mut last = count::last_index(self.size)?;
        let mut reached = leaf_hash(leaf)?;
        for sibling in &self.path {
            if last == 0 {
                return Err(Refusal::ProofPathLength);
            }
            if at % 2 == 1 || at == last {
                reached = node_hash(*sibling, reached)?;
                while at.is_multiple_of(2) && at != 0 {
                    at /= 2;
                    last /= 2;
                }
            } else {
                reached = node_hash(reached, *sibling)?;
            }
            at /= 2;
            last /= 2;
        }
        if last != 0 {
            return Err(Refusal::ProofPathLength);
        }
        if reached == root { Ok(()) } else { Err(Refusal::ProofDoesNotReachRoot) }
    }
}
