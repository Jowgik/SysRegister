//! Reads a time as its UTC date with its time of day.

use crate::refusal::Refusal;
use base::time::{Date, MICROS_PER_SECOND, SECONDS_PER_DAY, SECONDS_PER_HOUR, SECONDS_PER_MINUTE};

/// The lowest year the four-digit UTC form writes.
const YEAR_LOW: i64 = 0;
/// The highest year the four-digit UTC form writes.
const YEAR_HIGH: i64 = 9_999;

/// The UTC year, month, day, hour, minute and second of `micros`, every step checked: the day is the abstract unit's (`Date`).
pub(super) fn utc_parts(micros: i64) -> Result<(i64, i64, i64, i64, i64, i64), Refusal> {
    let date = Date::of_time(micros).map_err(|_beyond| Refusal::TimeBeyondRange)?;
    if !(YEAR_LOW..=YEAR_HIGH).contains(&date.year()) {
        return Err(Refusal::TimeBeyondRange);
    }
    let seconds = micros.checked_div(MICROS_PER_SECOND).ok_or(Refusal::TimeBeyondRange)?;
    let in_day = seconds.checked_rem(SECONDS_PER_DAY).ok_or(Refusal::TimeBeyondRange)?;
    let hour = in_day.checked_div(SECONDS_PER_HOUR).ok_or(Refusal::TimeBeyondRange)?;
    let rest = in_day.checked_rem(SECONDS_PER_HOUR).ok_or(Refusal::TimeBeyondRange)?;
    let minute = rest.checked_div(SECONDS_PER_MINUTE).ok_or(Refusal::TimeBeyondRange)?;
    let second = rest.checked_rem(SECONDS_PER_MINUTE).ok_or(Refusal::TimeBeyondRange)?;
    Ok((date.year(), date.month(), date.day(), hour, minute, second))
}
