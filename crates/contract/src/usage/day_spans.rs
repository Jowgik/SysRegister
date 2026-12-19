//! Cuts a period into its UTC days.

use std::io::{Error, ErrorKind};

/// Microseconds in one UTC day: Unix time counts no leap second, so every UTC day starts at a multiple of it.
pub const MICROS_PER_DAY: i64 = 86_400_000_000;

/// The UTC days of `[start_micros, end_micros)`, each `[start, end)`: the first starts at `start_micros`, each later one at a UTC
/// midnight, and the last ends at `end_micros`. An empty period has no day.
///
/// # Errors
/// `InvalidInput` when the period runs backwards; `InvalidData` when a midnight passes what an i64 of microseconds holds.
pub fn day_spans(start_micros: i64, end_micros: i64) -> Result<Vec<(i64, i64)>, Error> {
    if start_micros > end_micros {
        return Err(Error::new(ErrorKind::InvalidInput, "a usage period ends before it starts"));
    }
    let mut spans = Vec::new();
    let mut cursor = start_micros;
    while cursor < end_micros {
        let midnight = cursor
            .checked_div_euclid(MICROS_PER_DAY)
            .and_then(|day| day.checked_add(1))
            .and_then(|next| next.checked_mul(MICROS_PER_DAY))
            .ok_or(Error::new(ErrorKind::InvalidData, "a usage day passes the time's range"))?;
        let end = midnight.min(end_micros);
        spans.push((cursor, end));
        cursor = end;
    }
    Ok(spans)
}
