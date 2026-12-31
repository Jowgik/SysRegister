//! The record run again (docs/design.md, section 9): the read of a wall's record through its writer, recovery from the stored changes and
//! the determinism check. A child of the record, above the walls, the writer and its memory; the record itself names none of them, so
//! the writer reads what it starts from with no link back.

pub mod checking;
mod reading;
mod recovering;
mod runs;
mod units;
