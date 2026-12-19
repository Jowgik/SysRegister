//! The unproven attempts (founder-rulings.md#identity-agent-permission, Decided 2026-11-15c: "if forged attempt isn't written,
//! how we keep track?", "b sounds good", "ii is good"). An attempt whose trigger is not proven stays no transaction
//! (founder-rulings.md#transaction, "1. is ok."); the wall's writer counts it in memory by its refusal (`Attempts`), and writes
//! one row for each refusal that had any, with the count and the first and the last time since the row before, in the database
//! transaction of its next batch that writes an act, or on its timer of one minute when no such batch comes. The table is
//! insert-only (`Lends`), tagged (design.md E4) and outside the sealed record: no block covers it, and no decision reads it; only
//! the audit read (`Walls::attempts`) does. A row holds no payload, no reason and no custom key, so the table is bounded by the
//! walls, the refusal codes and the minutes.
//!
//! The counts are in the writer's memory until they are written: a writer that crashes loses the counts it has not written yet.
//! A writer that is closed writes them before it ends.

pub mod audited;
mod auditing;
pub mod counting;
pub mod counts;
pub mod names;
pub mod row;
mod taking;

pub use audited::Audited;
pub use counts::{Attempts, Tally};
pub use names::AttemptColumn;
pub use row::AttemptRow;
