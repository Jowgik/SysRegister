//! The least to the most a value may be.

use crate::declaration::refusal::FactRefusal as Refusal;

/// The least and the most a value may be, both admitted: the least is never above the most. A time is held as its micros and
/// an amount as its minor units, the whole numbers the store keeps; each is checked to be a time or an amount before the span
/// is made (`Limits::parse`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub(super) least: i64,
    pub(super) most: i64,
}

impl Span {
    /// The span from `least` to `most`.
    ///
    /// # Errors
    /// `LimitsReversed` when `least` is above `most`.
    pub fn of(least: i64, most: i64) -> Result<Self, Refusal> {
        if least > most { Err(Refusal::LimitsReversed) } else { Ok(Self { least, most }) }
    }

    /// The least.
    #[must_use]
    pub const fn least(&self) -> i64 {
        self.least
    }

    /// The most.
    #[must_use]
    pub const fn most(&self) -> i64 {
        self.most
    }

    /// A span of lengths: none below 0, none above `limit`, the most a value of the type holds.
    pub(super) fn length(least: i64, most: i64, limit: usize) -> Result<Self, Refusal> {
        let limit = i64::try_from(limit).map_err(|_too_large| Refusal::LimitOutOfType)?;
        if least < 0 || most > limit { Err(Refusal::LimitOutOfType) } else { Self::of(least, most) }
    }
}
