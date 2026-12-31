//! What the sealer signs.

use crate::block::Block;
use base::id::Uuid;

/// The context every signed message starts with, so a signature of a head is a signature of nothing else.
const CONTEXT: &str = "jowgik.sealed-head.1";

/// What the sealer signs: a wall, a commit's number in it, and the head of that commit's block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Head {
    pub(super) wall: Uuid,
    pub(super) sequence: i64,
    /// The head of the commit's block.
    pub(super) block: [u8; 32],
}

impl Head {
    /// The head of a block the writer made or the verifier found intact.
    #[must_use]
    pub const fn of(block: &Block) -> Self {
        Self { wall: block.wall(), sequence: block.sequence(), block: block.head() }
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The commit's number in the wall.
    #[must_use]
    pub const fn sequence(&self) -> i64 {
        self.sequence
    }

    /// The block's head.
    #[must_use]
    pub const fn head(&self) -> [u8; 32] {
        self.block
    }

    /// The bytes the sealer signs: the context, the wall's 16 bytes, the number's 8 and the head's 32, each of a fixed length,
    /// so no two heads share a message.
    #[must_use]
    pub fn message(&self) -> Vec<u8> {
        base::signed::message(&[CONTEXT.as_bytes(), self.wall.as_bytes(), &self.sequence.to_be_bytes(), &self.block])
    }
}
