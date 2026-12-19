//! The applying of a batch to the wall's root.

use super::applied::Applied;
use super::batch::Batch;
use super::changed::Given;
use super::hashes::leaf_hash;
use super::placement::place;
use super::root::WallRoot;
use super::tree::Tree;
use crate::refusal::Refusal;
use std::collections::BTreeMap;

impl WallRoot {
    /// Apply a batch: set each changed unit's leaf, then recompute every branch above a changed leaf once.
    ///
    /// # Errors
    /// The abstract unit's refusal from the hash. The tree is then empty until the writer loads it again from the store.
    pub fn apply(&mut self, batch: &Batch) -> Result<Applied, Refusal> {
        let mut leaves: BTreeMap<u128, [u8; 32]> = BTreeMap::new();
        let mut held: Vec<(u128, [u8; 32])> = Vec::new();
        for unit in batch.iter() {
            let at = place(unit.unit);
            let leaf = match unit.given {
                Given::Unit(hash) => {
                    held.push((at, hash));
                    leaf_hash(at, hash)?
                }
                Given::StoredNode(node) => node,
            };
            let _once = leaves.insert(at, leaf);
        }
        // Every leaf's hash first, then the tree: a hash that fails changes nothing.
        let changes: Vec<(u128, [u8; 32])> = leaves.into_iter().collect();
        let mut changed = Vec::with_capacity(changes.len().checked_mul(2).ok_or(Refusal::CountBeyondRange)?);
        let tree = std::mem::replace(&mut self.tree, Tree::Empty);
        self.tree = tree.grown(&changes, self.empty, &mut changed)?;
        self.units.extend(held);
        changed.sort_unstable();
        Ok(Applied { root: self.root(), path: changed })
    }
}
