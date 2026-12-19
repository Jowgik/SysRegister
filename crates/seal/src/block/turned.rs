//! The turning of a block into its stored form, with its way back.

use super::sealed_block::Block;
use super::stored_block::Stored;

impl Block {
    /// The block as the store holds it: the same fields, moved, no longer known to be checked.
    #[must_use]
    pub fn stored(self) -> Stored {
        let Self { wall, sequence, previous, wall_root, entries, head } = self;
        Stored { wall, sequence, previous, wall_root, entries, head }
    }
}

impl Stored {
    /// The block, once the verifier has found its head the head of its fields and its place in the chain right.
    pub(crate) fn sealed(self) -> Block {
        let Self { wall, sequence, previous, wall_root, entries, head } = self;
        Block { wall, sequence, previous, wall_root, entries, head }
    }
}
