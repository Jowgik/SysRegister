//! One difference, with the act it is of.

use crate::recorded::act::Act;
use crate::recorded::difference::Difference;
use base::id::Uuid;

/// One difference, with the act it is of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    act: Uuid,
    sequence: i64,
    difference: Difference,
}

impl Finding {
    /// The transaction of the act, or the trigger of the repeat.
    #[must_use]
    pub const fn act(&self) -> Uuid {
        self.act
    }

    /// The act's place in the wall's sequence.
    #[must_use]
    pub const fn sequence(&self) -> i64 {
        self.sequence
    }

    /// What differs.
    #[must_use]
    pub const fn difference(&self) -> &Difference {
        &self.difference
    }
}

impl Act {
    pub(super) fn finding(&self, difference: Difference) -> Finding {
        Finding { act: self.id(), sequence: self.sequence, difference }
    }
}
