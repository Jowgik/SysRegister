//! The reading of an ISO 8601 UTC second.

use contract::refusal::Refusal;

fn digits(slice: &[u8]) -> Result<i64, Refusal> {
    let mut value = 0_i64;
    for byte in slice {
        if !byte.is_ascii_digit() {
            return Err(Refusal::QueryValueWrong);
        }
        value = value.checked_mul(10).and_then(|held| held.checked_add(i64::from(byte.saturating_sub(b'0')))).ok_or(Refusal::QueryValueWrong)?;
    }
    Ok(value)
}

fn leap(year: i64) -> Result<bool, Refusal> {
    let by4 = year.checked_rem(4).ok_or(Refusal::QueryValueWrong)?;
    let by100 = year.checked_rem(100).ok_or(Refusal::QueryValueWrong)?;
    let by400 = year.checked_rem(400).ok_or(Refusal::QueryValueWrong)?;
    Ok((by4 == 0 && by100 != 0) || by400 == 0)
}

fn month_days(year: i64, month: i64) -> Result<i64, Refusal> {
    if month == 1 || month == 3 || month == 5 || month == 7 || month == 8 || month == 10 || month == 12 {
        Ok(31)
    } else if month == 4 || month == 6 || month == 9 || month == 11 {
        Ok(30)
    } else if month == 2 {
        if leap(year)? {
            Ok(29)
        } else {
            Ok(28)
        }
    } else {
        Err(Refusal::QueryValueWrong)
    }
}

fn days_from_civil(year: i64, month: i64, day: i64) -> Result<i64, Refusal> {
    let y = if month <= 2 { year.checked_sub(1).ok_or(Refusal::QueryValueWrong)? } else { year };
    let shifted = if y >= 0 { y } else { y.checked_sub(399).ok_or(Refusal::QueryValueWrong)? };
    let era = shifted.checked_div(400).ok_or(Refusal::QueryValueWrong)?;
    let yoe = y.checked_sub(era.checked_mul(400).ok_or(Refusal::QueryValueWrong)?).ok_or(Refusal::QueryValueWrong)?;
    let mp = if month > 2 { month.checked_sub(3).ok_or(Refusal::QueryValueWrong)? } else { month.checked_add(9).ok_or(Refusal::QueryValueWrong)? };
    let numerator = mp.checked_mul(153).and_then(|held| held.checked_add(2)).ok_or(Refusal::QueryValueWrong)?;
    let doy = numerator.checked_div(5).and_then(|held| held.checked_add(day)).and_then(|held| held.checked_sub(1)).ok_or(Refusal::QueryValueWrong)?;
    let doy4 = yoe.checked_div(4).ok_or(Refusal::QueryValueWrong)?;
    let doy100 = yoe.checked_div(100).ok_or(Refusal::QueryValueWrong)?;
    let doe = yoe.checked_mul(365).and_then(|held| held.checked_add(doy4)).and_then(|held| held.checked_sub(doy100)).and_then(|held| held.checked_add(doy)).ok_or(Refusal::QueryValueWrong)?;
    era.checked_mul(146_097).and_then(|held| held.checked_add(doe)).and_then(|held| held.checked_sub(719_468)).ok_or(Refusal::QueryValueWrong)
}

fn slice_ref(bytes: &[u8], from: usize, to: usize) -> Result<&[u8], Refusal> {
    bytes.get(from..to).ok_or(Refusal::QueryValueWrong)
}

/// An ISO 8601 UTC second `YYYY-MM-DDTHH:MM:SSZ` as microseconds.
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
    if !(1..=12).contains(&month) {
        return Err(Refusal::QueryValueWrong);
    }
    if !(1..=month_days(year, month)?).contains(&day) {
        return Err(Refusal::QueryValueWrong);
    }
    if hour > 23 || minute > 59 || second > 59 {
        return Err(Refusal::QueryValueWrong);
    }
    let days = days_from_civil(year, month, day)?;
    let in_day = hour
        .checked_mul(3_600)
        .and_then(|held| minute.checked_mul(60).and_then(|more| held.checked_add(more)))
        .and_then(|held| held.checked_add(second))
        .ok_or(Refusal::QueryValueWrong)?;
    let seconds = days.checked_mul(86_400).and_then(|held| held.checked_add(in_day)).ok_or(Refusal::QueryValueWrong)?;
    seconds.checked_mul(1_000_000).ok_or(Refusal::TimeBeyondRange)
}
