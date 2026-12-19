//! A wall's blocks as stored.

use crate::block::Stored;
use crate::tip::Last;
use base::id::Uuid;

/// A wall's blocks as stored, in the order stored: the data the verifier reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chain {
    pub(super) wall: Uuid,
    pub(super) blocks: Vec<Stored>,
}

impl Chain {
    /// The blocks of `wall` as the store holds them, in the order stored.
    #[must_use]
    pub const fn of(wall: Uuid, blocks: Vec<Stored>) -> Self {
        Self { wall, blocks }
    }

    /// The wall the blocks are of.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The blocks as stored.
    #[must_use]
    pub fn blocks(&self) -> &[Stored] {
        &self.blocks
    }

    /// Where the chain ends as stored: none, or the last block's number and head, unchecked.
    #[must_use]
    pub fn last(&self) -> Last {
        match self.blocks.last() {
            None => Last::Nothing,
            Some(block) => Last::Sealed { sequence: block.sequence(), head: block.head() },
        }
    }
}
