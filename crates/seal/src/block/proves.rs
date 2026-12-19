//! The proof of a leaf in a block.

use super::sealed_block::Block;
use crate::refusal::Refusal;
use crate::table::Table;
use crate::tree::Proof;

impl Block {
    /// Whether `leaf` was among the leaves this commit wrote in `table`: its proof must be of the leaf count this block
    /// holds for the table and lead to the root it holds.
    ///
    /// # Errors
    /// `ProofTableNotInBlock` when the commit wrote nothing in `table`; `ProofSizeNotTheBlocks` when the proof is of
    /// another size; the proof's own refusals from `Proof::verify`.
    pub fn proves(&self, table: &Table, leaf: [u8; 32], proof: &Proof) -> Result<(), Refusal> {
        let entry = self.entry(table).ok_or(Refusal::ProofTableNotInBlock)?;
        if proof.size() != entry.count {
            return Err(Refusal::ProofSizeNotTheBlocks);
        }
        proof.verify(leaf, entry.root)
    }
}
