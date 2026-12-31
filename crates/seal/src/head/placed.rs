//! The rule of where a head falls in a store.

use super::signed::SignedHead;
use crate::refusal::Refusal;
use crate::sequence;

impl SignedHead {
    /// Where this head falls in a store whose latest number for its wall is `latest`, none when the store holds no head of
    /// the wall: the store's write rule, one home for every store. A wall's heads are written in order from 1 with no gap.
    ///
    /// # Errors
    /// `PublishRefused` when the number is past the one after the latest (or past 1 for a wall with none); the sequence's
    /// refusal when the latest is not a number a head can hold.
    pub fn placed(&self, latest: &Latest) -> Result<Placed, Refusal> {
        let next = match latest {
            Latest::Nothing => sequence::FIRST,
            Latest::At(last) => sequence::following(*last)?,
        };
        match self.head.sequence.cmp(&next) {
            std::cmp::Ordering::Less => Ok(Placed::Written),
            std::cmp::Ordering::Equal => Ok(Placed::Next),
            std::cmp::Ordering::Greater => Err(Refusal::PublishRefused),
        }
    }
}

/// The latest number a store holds a head of a wall at: none, or that number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Latest {
    /// The store holds no head of the wall.
    Nothing,
    /// The store's latest head of the wall is at this number.
    At(i64),
}

/// Where a head written to a store falls against the wall's latest head there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Placed {
    /// Its number is at or below the latest: the store holds a head there, and `SignedHead::settled` decides the write.
    Written,
    /// Its number is the one after the latest, or 1 for a wall with none: the store writes it.
    Next,
}
