//! A chain the verifier found intact.

use crate::block::Block;
use crate::tip::Last;
use base::id::Uuid;
use std::collections::BTreeMap;

/// A chain the verifier found intact: every block is a `Block`, its head the head of its fields, its place in the numbering
/// and its link right, and the published head, if any, reached. Only `Chain::intact` makes one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Intact {
    pub(super) wall: Uuid,
    pub(super) blocks: BTreeMap<i64, Block>,
}

impl Intact {
    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The blocks keyed by their number, lowest first.
    #[must_use]
    pub const fn blocks(&self) -> &BTreeMap<i64, Block> {
        &self.blocks
    }

    /// The block numbered `sequence`.
    #[must_use]
    pub fn block(&self, sequence: i64) -> Option<&Block> {
        self.blocks.get(&sequence)
    }

    /// The block numbered `sequence`, given up by the chain that held it: none when the chain holds no such number.
    #[must_use]
    pub fn into_block(mut self, sequence: i64) -> Option<Block> {
        self.blocks.remove(&sequence)
    }

    /// Where the chain ends.
    #[must_use]
    pub fn last(&self) -> Last {
        match self.blocks.last_key_value() {
            None => Last::Nothing,
            Some((&sequence, block)) => Last::Sealed { sequence, head: block.head() },
        }
    }
}
