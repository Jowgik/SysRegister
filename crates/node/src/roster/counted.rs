//! Where a node stood before a row.

use super::tally::Tally;
use crate::change::Step;
use crate::refusal::Refusal;
use record::line;

/// Where a node stood before a row: nobody ever joined it, or the tally of its last row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Counted {
    /// No row of the node is held: the next is its first, after a count of none.
    Never,
    /// The tally of its last row.
    Last(Tally),
}

impl Counted {
    /// The place and the count after a row of `step` after this one.
    pub(super) fn after(&self, step: &Step) -> Result<(i64, i64), Refusal> {
        let (place, count) = match self {
            Self::Last(last) => (last.place.checked_add(1).ok_or(Refusal::CountOverflow)?, last.count),
            Self::Never => (line::FIRST, 0),
        };
        let count = match step {
            Step::Join => count.checked_add(1),
            Step::Leave => count.checked_sub(1),
        };
        Ok((place, count.ok_or(Refusal::CountOverflow)?))
    }
}
