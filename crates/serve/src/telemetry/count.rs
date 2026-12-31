//! One of the telemetry's counts.

use contract::refusal::Refusal;
use contract::wire;

/// How many of one thing the front saw since it started, or that it saw more than a size holds. A count past its range is never held at
/// the largest number: the read that shows it is refused, and the request that made it so is answered as it is.
#[derive(Debug, Clone,PartialEq, Eq)]
pub enum Count {
    /// So many.
    Held(usize),
    /// More than a size holds.
    Beyond,
}

impl Count {
    /// A count of nothing yet.
    pub(super) const fn none() -> Self {
        Self::Held(0)
    }

    /// One more counted.
    pub(super) const fn add_one(&mut self) {
        *self = match *self {
            Self::Held(seen) => match seen.checked_add(1) {
                Some(more) => Self::Held(more),
                None => Self::Beyond,
            },
            Self::Beyond => Self::Beyond,
        };
    }

    /// `more` more counted: past what a size holds, the count is held as beyond.
    pub(super) fn add(&mut self, more: u64) {
        *self = match *self {
            Self::Held(seen) => match usize::try_from(more) {
                Ok(add) => match seen.checked_add(add) {
                    Some(more) => Self::Held(more),
                    None => Self::Beyond,
                },
                Err(_beyond) => Self::Beyond,
            },
            Self::Beyond => Self::Beyond,
        };
    }

    /// The count as the wire shows it.
    ///
    /// # Errors
    /// `CountBeyondRange` for a count past a size, or past 63 bits.
    pub(super) fn shown(&self) -> Result<i64, Refusal> {
        match self {
            Self::Held(seen) => wire::counted(*seen),
            Self::Beyond => Err(wire::count::beyond_range()),
        }
    }
}
