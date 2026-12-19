//! Time (founder-rulings.md#time, "we keep track of all times a unit is moved it's state"; founder,
//! "time is core", a ruling no doc holds; founder-rulings.md#atoms-and-units, 2026-11-12, "agreed with the recommendation."): the system time of a
//! change, in microseconds since 1970-01-01 UTC, set by the wall's one writer (founder-rulings.md#transaction), never by a
//! caller: no function of this crate reads a clock, so the engine's writer is the only place a time is taken. A time is one
//! plain value, so it is defined once as its check, `parse`, and held as a plain private `i64` of the unit it stamps, never in
//! a single-field type (ban 17). A wall's times never go back, and `Last::admit` is the one home of that rule: the system
//! clock and a replayed record both pass through it.

pub mod last;
pub mod moment;

pub use last::{Last, Stamp};
pub use moment::parse;
