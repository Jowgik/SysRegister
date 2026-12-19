//! The tree below one place.

use super::placement::BITS;
use super::span::Span;
use crate::refusal::Refusal;

/// The tree below one place: no unit, one unit's leaf, or a branch where the ids below it part. Public so the compile-proof
/// corpus can name it; no function outside this module takes or gives one, and `WallRoot` holds its own privately.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tree {
    /// No unit.
    Empty,
    /// One unit's leaf.
    Leaf {
        /// Its place: the unit's id.
        at: u128,
        /// The leaf's hash, over the unit's id and its hash.
        hash: [u8; 32],
    },
    /// A branch where the ids below it part.
    Branch {
        /// Its level: one above the highest bit its two sides differ in.
        level: u32,
        /// Its place at that level: the ids' bits above it.
        at: u128,
        /// Its hash, over its level and its two sides' hashes.
        hash: [u8; 32],
        /// The tree on the side whose bit below the level is 0, never empty.
        left: Box<Self>,
        /// The tree on the side whose bit below the level is 1, never empty.
        right: Box<Self>,
    },
}

impl Tree {
    /// Its hash: the empty leaf's, the leaf's or the branch's.
    pub(super) const fn hash(&self, empty: [u8; 32]) -> [u8; 32] {
        match self {
            Self::Empty => empty,
            Self::Leaf { hash, .. } | Self::Branch { hash, .. } => *hash,
        }
    }

    /// Its level and an id that agrees with every id below it on the bits above that level, or `Empty`.
    pub(super) fn span(&self) -> Result<Span, Refusal> {
        match self {
            Self::Empty => Ok(Span::Empty),
            Self::Leaf { at, .. } => Ok(Span::Over { level: 0, any: *at }),
            Self::Branch { level, at, .. } => {
                if *level == BITS {
                    return Ok(Span::Over { level: *level, any: 0 });
                }
                let shift = *level;
                Ok(Span::Over { level: *level, any: at.checked_shl(shift).ok_or(Refusal::CountBeyondRange)? })
            }
        }
    }
}
