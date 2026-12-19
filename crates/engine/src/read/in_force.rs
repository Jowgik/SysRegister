//! Chooses the version in force at a business date.

use super::chosen::Chosen;
use super::dated_version::InForce;

/// The version in force at the business date `at`, by one rule for every wall and every kind (docs/design/business-date.md, step
/// 4): of the versions `dates_in_force` dated, the one with the greatest number whose act's system time is at or before `at` (the
/// prefix `last_stood` gives) and whose business date in force is at or before `at`. None when no version stood dated by then: the
/// unit did not stand at the date, an absence and not a version 0.
#[must_use]
pub fn in_force<'a>(dated: &[InForce<'a>], at: i64) -> Option<Chosen<'a>> {
    dated
        .iter()
        .filter(|held| held.version.time() <= at && held.date <= at)
        .max_by_key(|held| held.version.version())
        .map(|held| Chosen { version: held.version, date: held.date, at })
}
