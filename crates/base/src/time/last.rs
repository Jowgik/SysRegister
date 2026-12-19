//! The rule that a wall's times never go back.

use super::moment::parse;
use crate::refusal::Refusal;

/// The time of a wall's last transaction: none yet, or when. `Was` is made only by its parser (`was`), so no time before 1970
/// stands as a wall's last time; outside this crate it is matched as `Was { 0: time, .. }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Last {
    /// The wall has no transaction.
    Never,
    /// The time of the wall's last transaction, in microseconds.
    #[non_exhaustive]
    Was(i64),
}

impl Last {
    /// The wall's last time, a stored or taken time through the one parser of a time (`parse`).
    ///
    /// # Errors
    /// `TimeBeforeEpoch` when it is before 1970.
    pub const fn was(micros: i64) -> Result<Self, Refusal> {
        match parse(micros) {
            Ok(was) => Ok(Self::Was(was)),
            Err(refusal) => Err(refusal),
        }
    }

    /// `next` as the wall's next time: a time through the one parser of a time (`parse`), taken when the wall has none yet or
    /// when it is not before the last one (two changes in one microsecond share it), and otherwise the wall's last time, at which
    /// the change is refused with `ClockWentBack`.
    ///
    /// # Errors
    /// `TimeBeforeEpoch` when `next` is before 1970.
    pub const fn admit(self, next: i64) -> Result<Stamp, Refusal> {
        let next = match parse(next) {
            Ok(next) => next,
            Err(refusal) => return Err(refusal),
        };
        match self {
            Self::Never => Ok(Stamp::Taken(next)),
            Self::Was(was) => {
                if next >= was {
                    Ok(Stamp::Taken(next))
                } else {
                    Ok(Stamp::WentBack(was))
                }
            }
        }
    }
}

/// The time a change is given (`Last::admit`): the reading, or, when the reading is before the wall's last time, that last time,
/// at which the change's refusal (`ClockWentBack`) is recorded, so the wall's times never go back in its record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stamp {
    /// The reading, admitted.
    Taken(i64),
    /// The reading went back: the wall's last time, and the change is refused with `ClockWentBack`.
    WentBack(i64),
}
