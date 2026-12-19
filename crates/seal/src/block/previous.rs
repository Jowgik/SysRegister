//! What a block follows.

use crate::refusal::Refusal;

/// What a block follows: nothing, for the first block of a wall, or the head of the block before. The first block's
/// absence is a case, never a head of zeros.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Previous {
    /// The first block of its wall.
    First,
    /// A later block, after the block with this head.
    After([u8; 32]),
}

// Each case's number, as a declaring act's bytes hold it: given once, read back by `PreviousCase::from_number`.
base::numbered!(data Previous, number, PreviousCase, Refusal::PreviousUnknown, Previous::First = 1 as First, Previous::After(_) = 2 as After);
