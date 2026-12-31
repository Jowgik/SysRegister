//! The rule that a written head is never replaced.

use super::signed::SignedHead;
use crate::refusal::Refusal;

impl SignedHead {
    /// The write of this head settled against `held`, what the store holds at its number: the same head changes nothing; another
    /// is never replaced.
    ///
    /// # Errors
    /// `PublishConflict` when the store holds another head at the number; `PublishUnsettled` when it holds none there.
    pub fn settled(&self, held: &Stands<'_>) -> Result<(), Refusal> {
        match held {
            Stands::Present(same) if same.head == self.head => Ok(()),
            Stands::Present(_other) => Err(Refusal::PublishConflict),
            Stands::Absent => Err(Refusal::PublishUnsettled),
        }
    }
}

/// What a store holds at one number of a wall: nothing, or the signed head written there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stands<'a> {
    /// No head is written at that number.
    Absent,
    /// The head written at that number.
    Present(&'a SignedHead),
}
