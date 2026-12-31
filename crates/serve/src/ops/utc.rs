//! The reading of an ISO 8601 UTC second.

use base::time::Date;
use contract::refusal::Refusal;

fn digits(slice: &[u8]) -> Result<i64, Refusal> {
    let mut value = 0_i64;
    for byte in slice {
        let digit = char::from(*byte).to_digit(10).ok_or(Refusal::QueryValueWrong)?;
        value = value.checked_mul(10).and_then(|held| held.checked_add(i64::from(digit))).ok_or(Refusal::QueryValueWrong)?;
    }
    Ok(value)
}

fn slice_ref(bytes: &[u8], from: usize, to: usize) -> Result<&[u8], Refusal> {
    bytes.get(from..to).ok_or(Refusal::QueryValueWrong)
}

/// An ISO 8601 UTC second `YYYY-MM-DDTHH:MM:SSZ` as microseconds: its day is the abstract unit's (`Date`), so a day its month does not
/// have is refused there.
pub(crate) fn parse_utc(text: &str) -> Result<i64, Refusal> {
    let bytes = text.as_bytes();
    if bytes.len() != 20 {
        return Err(Refusal::QueryValueWrong);
    }
    let at = |place: usize| -> Result<u8, Refusal> { bytes.get(place).copied().ok_or(Refusal::QueryValueWrong) };
    if at(4)? != b'-' || at(7)? != b'-' || at(10)? != b'T' || at(13)? != b':' || at(16)? != b':' || at(19)? != b'Z' {
        return Err(Refusal::QueryValueWrong);
    }
    let year = digits(slice_ref(bytes, 0, 4)?)?;
    let month = digits(slice_ref(bytes, 5, 7)?)?;
    let day = digits(slice_ref(bytes, 8, 10)?)?;
    let hour = digits(slice_ref(bytes, 11, 13)?)?;
    let minute = digits(slice_ref(bytes, 14, 16)?)?;
    let second = digits(slice_ref(bytes, 17, 19)?)?;
    if hour > 23 || minute > 59 || second > 59 {
        return Err(Refusal::QueryValueWrong);
    }
    let days = Date::of(year, month, day).and_then(|date| date.days()).map_err(|_no_day| Refusal::QueryValueWrong)?;
    let in_day = hour
        .checked_mul(base::time::SECONDS_PER_HOUR)
        .and_then(|held| minute.checked_mul(base::time::SECONDS_PER_MINUTE).and_then(|more| held.checked_add(more)))
        .and_then(|held| held.checked_add(second))
        .ok_or(Refusal::QueryValueWrong)?;
    let seconds = days.checked_mul(base::time::SECONDS_PER_DAY).and_then(|held| held.checked_add(in_day)).ok_or(Refusal::QueryValueWrong)?;
    seconds.checked_mul(base::time::MICROS_PER_SECOND).ok_or(Refusal::TimeBeyondRange)
}
