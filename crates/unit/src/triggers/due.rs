//! When a unit of a scheduled origin's kind is due.

use crate::refusal::Refusal;
use base::id::Uuid;
use base::time;

/// When a unit of a scheduled origin's kind is due: a closed choice, matched whole by every caller with no catch-all arm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Due {
    /// The kind's own: first due at `first`, again each `period`, both in microseconds, the same for every unit of the kind.
    Period {
        /// The first due time.
        first: i64,
        /// The period.
        period: i64,
    },
    /// A time each unit states: the unit is due at the time its fact of `attribute` holds, and not due while it states none.
    Fact {
        /// The attribute of the time fact the kind declares.
        attribute: Uuid,
    },
}

// A due time's number in a stored body, given once and never moved.
base::numbered!(data Due, number, DueCase, Refusal::BodyMalformed, Due::Period { .. } = 1 as Period, Due::Fact { .. } = 2 as Fact);

impl Due {
    /// The kind's own due time, first due at `first` and again each `period` after.
    ///
    /// # Errors
    /// The abstract unit's `TimeBeforeEpoch` for a first time before 1970; `Unsatisfiable` for a period below one: no due time
    /// would follow the first.
    pub fn period(first: i64, period: i64) -> Result<Self, Refusal> {
        let first = time::parse(first)?;
        if period < 1 {
            return Err(Refusal::Unsatisfiable);
        }
        Ok(Self::Period { first, period })
    }

    /// The due time each unit states as its fact of `attribute`.
    #[must_use]
    pub const fn fact(attribute: Uuid) -> Self {
        Self::Fact { attribute }
    }
}
