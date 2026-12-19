//! Reads a time as its UTC date with its time of day.

use crate::refusal::Refusal;

/// Microseconds in one second.
pub(super) const MICROS_PER_SECOND: i64 = 1_000_000;
/// Seconds in one day.
pub(super) const SECONDS_PER_DAY: i64 = 86_400;
/// Seconds in one hour.
const SECONDS_PER_HOUR: i64 = 3_600;
/// Seconds in one minute.
const SECONDS_PER_MINUTE: i64 = 60;
/// The lowest year the four-digit UTC form writes.
const YEAR_LOW: i64 = 0;
/// The highest year the four-digit UTC form writes.
const YEAR_HIGH: i64 = 9_999;

/// The UTC year, month, day, hour, minute and second of `micros`, every step checked.
pub(super) fn utc_parts(micros: i64) -> Result<(i64, i64, i64, i64, i64, i64), Refusal> {
    if micros < 0 {
        return Err(Refusal::TimeBeyondRange);
    }
    let seconds = micros.checked_div(MICROS_PER_SECOND).ok_or(Refusal::TimeBeyondRange)?;
    let days = seconds.checked_div(SECONDS_PER_DAY).ok_or(Refusal::TimeBeyondRange)?;
    let in_day = seconds.checked_rem(SECONDS_PER_DAY).ok_or(Refusal::TimeBeyondRange)?;
    let hour = in_day.checked_div(SECONDS_PER_HOUR).ok_or(Refusal::TimeBeyondRange)?;
    let rest = in_day.checked_rem(SECONDS_PER_HOUR).ok_or(Refusal::TimeBeyondRange)?;
    let minute = rest.checked_div(SECONDS_PER_MINUTE).ok_or(Refusal::TimeBeyondRange)?;
    let second = rest.checked_rem(SECONDS_PER_MINUTE).ok_or(Refusal::TimeBeyondRange)?;
    let (year, month, day) = civil_date(days)?;
    Ok((year, month, day, hour, minute, second))
}

/// The civil UTC date of `days` since 1970-01-01, by Howard Hinnant's days-to-civil algorithm, every step checked.
///
/// # Errors
/// `TimeBeyondRange` for a day before 1970 or a date past year 9999.
fn civil_date(days: i64) -> Result<(i64, i64, i64), Refusal> {
    if days < 0 {
        return Err(Refusal::TimeBeyondRange);
    }
    let z = days.checked_add(719_468).ok_or(Refusal::TimeBeyondRange)?;
    let era = z.checked_div(146_097).ok_or(Refusal::TimeBeyondRange)?;
    let era_days = era.checked_mul(146_097).ok_or(Refusal::TimeBeyondRange)?;
    let doe = z.checked_sub(era_days).ok_or(Refusal::TimeBeyondRange)?;
    let minus_1460 = doe.checked_div(1_460).ok_or(Refusal::TimeBeyondRange)?;
    let plus_36524 = doe.checked_div(36_524).ok_or(Refusal::TimeBeyondRange)?;
    let minus_146096 = doe.checked_div(146_096).ok_or(Refusal::TimeBeyondRange)?;
    let yoe_part = doe
        .checked_sub(minus_1460)
        .ok_or(Refusal::TimeBeyondRange)?
        .checked_add(plus_36524)
        .ok_or(Refusal::TimeBeyondRange)?
        .checked_sub(minus_146096)
        .ok_or(Refusal::TimeBeyondRange)?;
    let yoe = yoe_part.checked_div(365).ok_or(Refusal::TimeBeyondRange)?;
    let y_era = era.checked_mul(400).ok_or(Refusal::TimeBeyondRange)?;
    let y = yoe.checked_add(y_era).ok_or(Refusal::TimeBeyondRange)?;
    let year_days = yoe.checked_mul(365).ok_or(Refusal::TimeBeyondRange)?;
    let leap_4 = yoe.checked_div(4).ok_or(Refusal::TimeBeyondRange)?;
    let century = yoe.checked_div(100).ok_or(Refusal::TimeBeyondRange)?;
    let year_part = year_days.checked_add(leap_4).ok_or(Refusal::TimeBeyondRange)?.checked_sub(century).ok_or(Refusal::TimeBeyondRange)?;
    let doy = doe.checked_sub(year_part).ok_or(Refusal::TimeBeyondRange)?;
    let mp = doy
        .checked_mul(5)
        .ok_or(Refusal::TimeBeyondRange)?
        .checked_add(2)
        .ok_or(Refusal::TimeBeyondRange)?
        .checked_div(153)
        .ok_or(Refusal::TimeBeyondRange)?;
    let day_offset = mp
        .checked_mul(153)
        .ok_or(Refusal::TimeBeyondRange)?
        .checked_add(2)
        .ok_or(Refusal::TimeBeyondRange)?
        .checked_div(5)
        .ok_or(Refusal::TimeBeyondRange)?;
    let day = doy.checked_sub(day_offset).ok_or(Refusal::TimeBeyondRange)?.checked_add(1).ok_or(Refusal::TimeBeyondRange)?;
    let month = if mp < 10 { mp.checked_add(3).ok_or(Refusal::TimeBeyondRange)? } else { mp.checked_sub(9).ok_or(Refusal::TimeBeyondRange)? };
    let year = if month <= 2 { y.checked_add(1).ok_or(Refusal::TimeBeyondRange)? } else { y };
    if !(YEAR_LOW..=YEAR_HIGH).contains(&year) {
        return Err(Refusal::TimeBeyondRange);
    }
    Ok((year, month, day))
}
