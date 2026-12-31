//! The proof that a sealed leaf is held under a later head.

use super::intact::Intact;
use crate::block::Block;
use crate::refusal::Refusal;
use crate::table::Table;
use crate::tree::Proof;

impl Intact {
    /// The block numbered `sealing` held under the block numbered `head`, both of this chain, which the verifier found intact
    /// from its first block: every block between them is checked, each head the head of its fields and each link right. A head
    /// holds the blocks at or below its number, so a leaf that block sealed is included in it.
    ///
    /// # Errors
    /// `BlockNotInChain` when the chain holds no block numbered `sealing` or none numbered `head`; `SealedAfterHead` when
    /// `sealing` is above `head`.
    pub fn included(&self, sealing: i64, head: i64) -> Result<Included<'_>, Refusal> {
        let sealed = self.block(sealing).ok_or(Refusal::BlockNotInChain)?;
        let under = self.block(head).ok_or(Refusal::BlockNotInChain)?;
        if sealing > head {
            return Err(Refusal::SealedAfterHead);
        }
        Ok(Included { sealing: sealed, head: under })
    }
}

/// The block that sealed a leaf and the head it is held under, both of one intact chain, the sealing block's number at or
/// below the head's. Made only by `Intact::included`, so a leaf proven in the sealing block is included in the head.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Included<'a> {
    sealing: &'a Block,
    head: &'a Block,
}

impl<'a> Included<'a> {
    /// The block that sealed the leaf.
    #[must_use]
    pub const fn sealing(&self) -> &'a Block {
        self.sealing
    }

    /// The head the sealing block is held under.
    #[must_use]
    pub const fn head(&self) -> &'a Block {
        self.head
    }

    /// Whether `leaf` was among the leaves the sealing block wrote in `table`, and so is included in the head.
    ///
    /// # Errors
    /// The refusals of `Block::proves`.
    pub fn proves(&self, table: &Table, leaf: [u8; 32], proof: &Proof) -> Result<(), Refusal> {
        self.sealing.proves(table, leaf, proof)
    }
}
