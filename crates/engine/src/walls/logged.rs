//! What came of reading one chain of a wall.

use crate::refusal::Refusal;
use base::id::Uuid;
use seal::verify::Chain;

/// A wall's blocks read by `Walls::stored_chains`: the wall, and its chain as stored or the refusal of its read.
#[derive(Debug)]
pub struct Logged {
    pub(super) wall: Uuid,
    pub(super) chain: Result<Chain, Refusal>,
}

impl Logged {
    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// Its chain as stored, or the refusal of its read.
    ///
    /// # Errors
    /// The refusal of its read.
    pub fn chain(self) -> Result<Chain, Refusal> {
        self.chain
    }
}
