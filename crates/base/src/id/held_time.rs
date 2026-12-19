//! The time an id's time field holds.

use crate::refusal::Refusal;
use uuid::Uuid;

/// Microseconds in a millisecond: a uuid version 7 counts its time field in milliseconds, a unit's times are microseconds.
pub(super) const MICROS_PER_MILLI: i64 = 1000;

/// The time a version 7 id's time field holds, in microseconds: its first 48 bits count milliseconds (RFC 9562, section 5.7).
///
/// # Errors
/// `ClockBeyondRange` when its microseconds do not fit an i64, which no 48-bit field gives.
pub fn micros(id: Uuid) -> Result<i64, Refusal> {
    let [t0, t1, t2, t3, t4, t5, ..] = *id.as_bytes();
    i64::from_be_bytes([0, 0, t0, t1, t2, t3, t4, t5]).checked_mul(MICROS_PER_MILLI).ok_or(Refusal::ClockBeyondRange)
}
