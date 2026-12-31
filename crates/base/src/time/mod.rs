//! Time (founder-rulings.md#time, "we keep track of all times a unit is moved it's state"; founder,
//! "time is core", a ruling no doc holds; founder-rulings.md#atoms-and-units, 2026-11-12, "agreed with the recommendation."): the system time of a
//! change, in microseconds since 1970-01-01 UTC, set by the wall's one writer (founder-rulings.md#transaction), never by a
//! caller: the engine's writer takes it from the database (`engine::writer::Clock`), and `clock` is a host's own time, which stamps
//! no change of a unit. A time is one
//! plain value, so it is defined once as its check, `parse`, and held as a plain private `i64` of the unit it stamps, never in
//! a single-field type (ban 17). A wall's times never go back, and `Last::admit` is the one home of that rule: the system
//! clock and a replayed record both pass through it.

/// Microseconds in one millisecond: a uuid version 7 counts its time field in milliseconds, a unit's times are microseconds.
pub const MICROS_PER_MILLI: i64 = 1_000;
/// Microseconds in one second.
pub const MICROS_PER_SECOND: i64 = 1_000_000;
/// Seconds in one minute.
pub const SECONDS_PER_MINUTE: i64 = 60;
/// Seconds in one hour.
pub const SECONDS_PER_HOUR: i64 = 3_600;
/// Seconds in one day.
pub const SECONDS_PER_DAY: i64 = 86_400;
/// Microseconds in one day.
pub const MICROS_PER_DAY: i64 = 86_400_000_000;
/// Nanoseconds in one second.
pub const NANOS_PER_SECOND: u64 = 1_000_000_000;

pub mod clock;
pub mod date;
pub mod last;
pub mod moment;

pub use clock::{Clock, System, Unread};
pub use date::{Date, months_after};
pub use last::{Last, Stamp};
pub use moment::parse;
