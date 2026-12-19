//! The act a block seals.

use crate::sealing::{BlockRow, Sealed};
use base::id::Uuid;
use base::mark::Read;

impl BlockRow<Read> {
    /// The act the block seals, by its transaction; a repeat's block seals no act, so it names none (`Found::scan`'s question).
    pub(super) fn act(&self) -> Option<Uuid> {
        match self.sealed() {
            Sealed::Act(tx) => Some(tx),
            Sealed::Repeat(_trigger) => None,
        }
    }
}
