//! The next due time on a kind's own schedule.

use crate::timed::fired::Fired;
use crate::timed::refusal::Refusal;

/// The next due time of a scheduled origin declared at `since`, after the last one started (`last`): the first time on its schedule
/// that is not before its first time or its declaration ("a new kind version changes later firings only"), and after `last`.
///
/// # Errors
/// `DueBeyondRange` when the next time, or a step of working it out, does not fit a number (a period of 0 included, which the
/// kind's own check refuses at its declaration).
pub(super) fn next_due(first: i64, period: i64, since: i64, fired: Fired) -> Result<i64, Refusal> {
    let floor = fired.floor(first, since)?;
    let behind = floor.checked_sub(first).ok_or(Refusal::DueBeyondRange)?;
    let steps = behind
        .checked_add(period.checked_sub(1).ok_or(Refusal::DueBeyondRange)?)
        .ok_or(Refusal::DueBeyondRange)?
        .checked_div(period)
        .ok_or(Refusal::DueBeyondRange)?;
    first.checked_add(steps.checked_mul(period).ok_or(Refusal::DueBeyondRange)?).ok_or(Refusal::DueBeyondRange)
}

impl Fired {
    /// The schedule's floor, the one definition of it: no due time is before the schedule's first time (`first`), before its
    /// declaration (`since`, "a new kind version changes later firings only") or at or before the last firing. The floor is the
    /// latest of the three, so the next due time is the first on the schedule at or after it.
    ///
    /// # Errors
    /// `DueBeyondRange` when the time after the last firing does not fit a number.
    fn floor(self, first: i64, since: i64) -> Result<i64, Refusal> {
        match self {
            Self::At(was) => Ok(first.max(since).max(was.checked_add(1).ok_or(Refusal::DueBeyondRange)?)),
            Self::Never => Ok(first.max(since)),
        }
    }
}
