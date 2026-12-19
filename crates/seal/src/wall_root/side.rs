//! A side of a branch.

use crate::refusal::Refusal;

/// A side of a branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Side {
    /// The side of the ids whose bit just below the branch's level is 0.
    Left,
    /// The side of the ids whose bit just below the branch's level is 1.
    Right,
}

impl Side {
    /// The side of a branch at `level` the id `at` lies on: the bit just below the level.
    pub(super) fn of(at: u128, level: u32) -> Result<Self, Refusal> {
        let bit = level.checked_sub(1).ok_or(Refusal::CountBeyondRange)?;
        let shift = bit;
        let moved = at.checked_shr(shift).ok_or(Refusal::CountBeyondRange)?;
        match (moved & 1).cmp(&0) {
            std::cmp::Ordering::Equal => Ok(Self::Left),
            std::cmp::Ordering::Greater | std::cmp::Ordering::Less => Ok(Self::Right),
        }
    }
}
