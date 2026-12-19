//! Writes a UTC time as text.

use crate::answer::utc_parts::utc_parts;
use crate::refusal::Refusal;

/// The UTC time `micros` (microseconds since 1970-01-01T00:00:00Z) as `YYYY-MM-DDTHH:MM:SSZ`, by integer arithmetic alone.
///
/// # Errors
/// `TimeBeyondRange` when `micros` is before 1970 or its year is outside 0000 to 9999.
pub fn utc_text(micros: i64) -> Result<String, Refusal> {
    let (year, month, day, hour, minute, second) = utc_parts(micros)?;
    Ok(format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z"))
}

/// The start of the UTC calendar month that holds `micros`, as `YYYY-MM-01T00:00:00Z`.
///
/// # Errors
/// As `utc_text`.
pub fn month_start_text(micros: i64) -> Result<String, Refusal> {
    let (year, month, _day, _hour, _minute, _second) = utc_parts(micros)?;
    Ok(format!("{year:04}-{month:02}-01T00:00:00Z"))
}
