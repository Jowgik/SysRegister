//! Where a member stood at a node before a row.

use super::standing::Standing;
use crate::change::Step;
use crate::refusal::Refusal;
use record::line;

/// Where a (node, member) stood before a row: it never joined, or the last row it has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stood {
    /// No row of the (node, member) is held: the next is its first.
    Never,
    /// Its last row.
    Last(Standing),
}

impl Stood {
    /// The sequence a row after this one has: `Numbered::checked` is its one writer.
    pub(crate) fn next(&self) -> Result<i64, Refusal> {
        match self {
            Self::Last(held) => held.sequence.checked_add(1).ok_or(Refusal::CountOverflow),
            Self::Never => Ok(line::FIRST),
        }
    }

    /// Whether a row of `step` follows this one: a join after none or after a leave, a leave after a join.
    pub(super) const fn follows(&self, step: Step) -> bool {
        match (step, self) {
            (Step::Join, Self::Last(Standing { step: Step::Join, .. })) | (Step::Leave, Self::Last(Standing { step: Step::Leave, .. }) | Self::Never) => false,
            (Step::Join, Self::Last(Standing { step: Step::Leave, .. }) | Self::Never) | (Step::Leave, Self::Last(Standing { step: Step::Join, .. })) => true,
        }
    }
}
