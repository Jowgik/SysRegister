//! The record unit (founder-rulings.md#atoms-and-units: "a core unit is the atomic representation of a record"): the
//! information layers a record unit holds beyond the abstract unit's id, time, hash and leaf. Value, fact, state with its
//! hash chain, and start, each its own module, each value typed and made only by a parser or a builder that returns a
//! `Result` (core-rules.md bar 11). The rules are pure functions over typed state the engine reads and hands in; no SQL,
//! no database library, no fallback (founder-rulings.md#no-sql-and-strict-code). Place, transaction and trigger are other units.

pub mod amount;
pub mod effect;
pub mod fact;
pub mod line;
pub mod path;
pub mod refusal;
pub mod start;
pub mod state;
pub mod value;
pub mod version;
