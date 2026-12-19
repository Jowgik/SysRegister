//! A span of time or of amounts, half open: it holds its start and not its end, so two spans that meet end to start do not
//! overlap and are adjacent. A span is never empty and never backwards. `overlaps`, `disjoint`, `contains`, `contains_point`
//! and `adjacent` are defined for two spans of one type; `no_two_overlap` is the check of a whole node's members. A span of
//! time does not meet a span of amounts: they are two types.

pub mod ranged;
pub mod spans;

pub use ranged::Ranged;
pub use spans::{AmountSpan, TimeSpan};
