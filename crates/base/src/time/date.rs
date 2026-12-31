//! A day of the civil UTC calendar, by integer arithmetic alone: the one home of what day a time is, what days a month has and what day
//! is a number of months later. It reads no clock.

use super::MICROS_PER_DAY;
use crate::refusal::Refusal;

/// The days from 0000-03-01, where a year of the arithmetic begins, to 1970-01-01.
const EPOCH_DAYS: i64 = 719_468;
/// The days of 400 years, after which the calendar repeats.
const ERA_DAYS: i64 = 146_097;
/// The years after which the calendar repeats.
const ERA_YEARS: i64 = 400;
/// The months of a year.
const YEAR_MONTHS: i64 = 12;

/// A day of the civil UTC calendar: made only by its checks, so a day its month does not have is no `Date`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Date {
    year: i64,
    month: i64,
    day: i64,
}

impl Date {
    /// The day `day` of the month `month` of `year`.
    ///
    /// # Errors
    /// `ClockBeyondRange` for a month that is not 1 to 12 or a day the month does not have.
    pub fn of(year: i64, month: i64, day: i64) -> Result<Self, Refusal> {
        if (1..=Self::month_days(year, month)?).contains(&day) { Ok(Self { year, month, day }) } else { Err(Refusal::ClockBeyondRange) }
    }

    /// The day `days` after 1970-01-01, by Howard Hinnant's days-to-civil algorithm, every step checked.
    ///
    /// # Errors
    /// `TimeBeforeEpoch` for a day before 1970; `ClockBeyondRange` past the days a number counts.
    pub fn of_days(days: i64) -> Result<Self, Refusal> {
        if days < 0 {
            return Err(Refusal::TimeBeforeEpoch);
        }
        Self::counted(days).ok_or(Refusal::ClockBeyondRange)
    }

    /// The day that holds `micros`, a time in microseconds since 1970-01-01T00:00:00Z.
    ///
    /// # Errors
    /// As `of_days`.
    pub fn of_time(micros: i64) -> Result<Self, Refusal> {
        Self::of_days(super::parse(micros)?.checked_div(MICROS_PER_DAY).ok_or(Refusal::ClockBeyondRange)?)
    }

    /// The day as the count of days makes it, or none past what a number holds.
    fn counted(days: i64) -> Option<Self> {
        let shifted = days.checked_add(EPOCH_DAYS)?;
        let era = shifted.checked_div(ERA_DAYS)?;
        let of_era = shifted.checked_rem(ERA_DAYS)?;
        let leaps = of_era.checked_div(1_460)?;
        let centuries = of_era.checked_div(36_524)?;
        let last = of_era.checked_div(146_096)?;
        let year_of_era = of_era.checked_sub(leaps)?.checked_add(centuries)?.checked_sub(last)?.checked_div(365)?;
        let before = year_of_era.checked_mul(365)?.checked_add(year_of_era.checked_div(4)?)?.checked_sub(year_of_era.checked_div(100)?)?;
        let of_year = of_era.checked_sub(before)?;
        // The months counted from March, so a leap day is the last day of a year of the arithmetic.
        let from_march = of_year.checked_mul(5)?.checked_add(2)?.checked_div(153)?;
        let day = of_year.checked_sub(Self::before_month(from_march)?)?.checked_add(1)?;
        let month = if from_march < 10 { from_march.checked_add(3)? } else { from_march.checked_sub(9)? };
        let march_year = year_of_era.checked_add(era.checked_mul(ERA_YEARS)?)?;
        let year = if month <= 2 { march_year.checked_add(1)? } else { march_year };
        Some(Self { year, month, day })
    }

    /// The days of a year of the arithmetic before its month `from_march`, March being 0.
    fn before_month(from_march: i64) -> Option<i64> {
        from_march.checked_mul(153)?.checked_add(2)?.checked_div(5)
    }

    /// The days the month `month` of `year` has: from its first day to the first day of the month after it.
    ///
    /// # Errors
    /// `ClockBeyondRange` for a month that is not 1 to 12, or past the days a number counts.
    fn month_days(year: i64, month: i64) -> Result<i64, Refusal> {
        if !(1..=YEAR_MONTHS).contains(&month) {
            return Err(Refusal::ClockBeyondRange);
        }
        let first = Self { year, month, day: 1 };
        let (after_year, after_month) = first.month_later(1).ok_or(Refusal::ClockBeyondRange)?;
        let after = Self { year: after_year, month: after_month, day: 1 };
        after.days()?.checked_sub(first.days()?).ok_or(Refusal::ClockBeyondRange)
    }

    /// The year.
    #[must_use]
    pub const fn year(&self) -> i64 {
        self.year
    }

    /// The month, 1 to 12.
    #[must_use]
    pub const fn month(&self) -> i64 {
        self.month
    }

    /// The day of the month, from 1.
    #[must_use]
    pub const fn day(&self) -> i64 {
        self.day
    }

    /// The days from 1970-01-01 to this day, below zero for a day before it.
    ///
    /// # Errors
    /// `ClockBeyondRange` past the days a number counts.
    pub fn days(&self) -> Result<i64, Refusal> {
        self.count().ok_or(Refusal::ClockBeyondRange)
    }

    /// The count of days, or none past what a number holds.
    fn count(&self) -> Option<i64> {
        let march_year = if self.month <= 2 { self.year.checked_sub(1)? } else { self.year };
        let era = march_year.checked_div_euclid(ERA_YEARS)?;
        let year_of_era = march_year.checked_rem_euclid(ERA_YEARS)?;
        let from_march = if self.month > 2 { self.month.checked_sub(3)? } else { self.month.checked_add(9)? };
        let of_year = Self::before_month(from_march)?.checked_add(self.day)?.checked_sub(1)?;
        let of_era = year_of_era.checked_mul(365)?.checked_add(year_of_era.checked_div(4)?)?.checked_sub(year_of_era.checked_div(100)?)?.checked_add(of_year)?;
        era.checked_mul(ERA_DAYS)?.checked_add(of_era)?.checked_sub(EPOCH_DAYS)
    }

    /// The same day of the month `months` later, or that month's last day when it has no such day: three months after 30 November is the
    /// last day of February.
    ///
    /// # Errors
    /// `ClockBeyondRange` past the years a number counts.
    pub fn later_by(&self, months: i64) -> Result<Self, Refusal> {
        let (year, month) = self.month_later(months).ok_or(Refusal::ClockBeyondRange)?;
        Ok(Self { year, month, day: self.day.min(Self::month_days(year, month)?) })
    }

    /// The year and the month `months` after this day's.
    fn month_later(&self, months: i64) -> Option<(i64, i64)> {
        let from_january = self.month.checked_sub(1)?.checked_add(months)?;
        Some((self.year.checked_add(from_january.checked_div_euclid(YEAR_MONTHS)?)?, from_january.checked_rem_euclid(YEAR_MONTHS)?.checked_add(1)?))
    }

    /// The day as `YYYY-MM-DD`.
    #[must_use]
    pub fn text(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// The time `months` calendar months after `micros`: the same time of the day `Date::later_by` gives.
///
/// # Errors
/// `TimeBeforeEpoch` for a time before 1970; `ClockBeyondRange` past the times a number holds.
pub fn months_after(micros: i64, months: i64) -> Result<i64, Refusal> {
    let in_day = super::parse(micros)?.checked_rem(MICROS_PER_DAY).ok_or(Refusal::ClockBeyondRange)?;
    let days = Date::of_time(micros)?.later_by(months)?.days()?;
    days.checked_mul(MICROS_PER_DAY).and_then(|start| start.checked_add(in_day)).ok_or(Refusal::ClockBeyondRange)
}
