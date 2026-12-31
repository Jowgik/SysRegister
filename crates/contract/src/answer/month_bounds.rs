//! Finds the bounds of the UTC calendar month a time stands in.

use crate::answer::utc_parts::utc_parts;
use base::time::{MICROS_PER_SECOND, SECONDS_PER_DAY};
use crate::refusal::Refusal;

/// The start and the end of the UTC calendar month that holds `now_micros` (microseconds since 1970-01-01T00:00:00Z):
/// the month's first day at 00:00:00 and `now_micros` itself, as the usage period `[start, end)`.
///
/// # Errors
/// `TimeBeyondRange` when `now_micros` is before 1970 or past the latest date the four-digit form writes.
pub fn month_bounds(now_micros: i64) -> Result<(i64, i64), Refusal> {
    let (_year, _month, day, _hour, _minute, _second) = utc_parts(now_micros)?;
    let seconds = now_micros.checked_div(MICROS_PER_SECOND).ok_or(Refusal::TimeBeyondRange)?;
    let days = seconds.checked_div(SECONDS_PER_DAY).ok_or(Refusal::TimeBeyondRange)?;
    let days_before = day.checked_sub(1).ok_or(Refusal::TimeBeyondRange)?;
    let start_days = days.checked_sub(days_before).ok_or(Refusal::TimeBeyondRange)?;
    let start_seconds = start_days.checked_mul(SECONDS_PER_DAY).ok_or(Refusal::TimeBeyondRange)?;
    let start_micros = start_seconds.checked_mul(MICROS_PER_SECOND).ok_or(Refusal::TimeBeyondRange)?;
    Ok((start_micros, now_micros))
}
