//! The civil calendar the engine adds months by (`base::time::Date`, `months_after`): every day reads back from its count, a month's last
//! day stands for a day it does not have, and a day no month has is refused. No assert macro (clippy.toml): each check returns
//! `Result<(), Failure>`.

use base::refusal::Refusal;
use base::time::{Date, MICROS_PER_DAY, months_after};
use support::failure::{Failure, same};

/// Every day of the 400 years from 1970 is its own count again.
#[test]
fn correct_every_day_reads_back_from_its_count() -> Result<(), Failure> {
    for days in 0_i64..146_097_i64 {
        let date = Date::of_days(days)?;
        same("the count of a day", &date.days()?, &days)?;
        same("the day made of its year, month and day", &Date::of(date.year(), date.month(), date.day())?, &date)?;
    }
    same("the first day", Date::of_days(0)?.text().as_str(), "1970-01-01")
}

/// Three months keep the day of the month, and end on the month's last day when it has no such day.
#[test]
fn correct_three_months_after_a_day_the_month_does_not_have_is_its_last_day() -> Result<(), Failure> {
    for (year, month, day, want) in [(2026, 12, 29, "2027-03-29"), (2026, 11, 30, "2027-02-28"), (2027, 11, 30, "2028-02-29"), (2026, 10, 1, "2027-01-01")] {
        same("three months after", Date::of(year, month, day)?.later_by(3)?.text().as_str(), want)?;
    }
    Ok(())
}

/// The time of the day is kept, and a time past what a number holds is refused.
#[test]
fn correct_the_time_of_the_day_is_kept_and_a_time_beyond_range_is_refused() -> Result<(), Failure> {
    let start = Date::of(2026, 12, 29)?.days()?.checked_mul(MICROS_PER_DAY).and_then(|start| start.checked_add(17)).ok_or_else(|| Failure::overflow("the time of 2026-12-29"))?;
    let after = months_after(start, 3)?;
    same("the day three months after", Date::of_time(after)?.text().as_str(), "2027-03-29")?;
    same("the time of that day", &after.checked_rem(MICROS_PER_DAY), &Some(17))?;
    same("a time past the last one", &months_after(i64::MAX, 3), &Err(Refusal::ClockBeyondRange))?;
    same("a time before 1970", &months_after(-1, 3), &Err(Refusal::TimeBeforeEpoch))
}

/// A day its month does not have and a month no year has are refused.
#[test]
fn enforced_a_day_its_month_does_not_have_is_refused() -> Result<(), Failure> {
    for (year, month, day) in [(2027, 2, 29), (2027, 13, 1), (2027, 0, 1), (2027, 4, 31), (2027, 1, 0)] {
        same("a day no calendar has", &Date::of(year, month, day), &Err(Refusal::ClockBeyondRange))?;
    }
    Ok(())
}
