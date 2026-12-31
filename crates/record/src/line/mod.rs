//! Line: a row's place within its transaction, counted from 1 with no gap. A transaction's facts and holdings are numbered
//! in the order the engine writes them, so the number is part of what the chain hashes (state.rs). A line number is one
//! plain value (founder-rulings.md#atoms-and-units, 2026-11-12, "agreed with the recommendation."), so it is defined once as
//! these functions and held as a plain private `i64` of the row it numbers, never in a single-field type (ban 17).

pub mod lines;
pub mod number;

pub use lines::Lines;
pub use number::{FIRST, next, parse, take};
