//! How a wall's last block stands to its anchored head.

use crate::publish::Publication;
use crate::tip::Last;
use std::cmp::Ordering;

/// How a wall's last sealed block stands to the head anchored for it (design.md:161-162: "Tag or head mismatch" and "Store
/// rolled back | Detected against the anchored head"). The anchored head is the one source: a block below it is a rollback, a
/// block past it or at its number with another head is a mismatch, and a block at its number with its head is matched. With no
/// head anchored there is nothing to compare, so every stored head stands matched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    /// The last sealed block is the anchored head, or no head is anchored.
    Matched,
    /// The last sealed block is below the anchored head: the store was rolled back.
    Behind,
    /// The last sealed block is past the anchored head, or at its number with another head: a tag or head mismatch.
    Mismatch,
}

impl Publication {
    /// How the last sealed block `last` stands to this anchored head, read from the head alone.
    #[must_use]
    pub fn standing(&self, last: Last) -> Standing {
        match (self, last) {
            (Self::Nothing, Last::Nothing | Last::Sealed { .. }) => Standing::Matched,
            (Self::Latest(_head), Last::Nothing) => Standing::Behind,
            (Self::Latest(head), Last::Sealed { sequence, head: stored }) => match sequence.cmp(&head.sequence()) {
                Ordering::Less => Standing::Behind,
                Ordering::Greater => Standing::Mismatch,
                Ordering::Equal if stored == head.head() => Standing::Matched,
                Ordering::Equal => Standing::Mismatch,
            },
        }
    }
}
