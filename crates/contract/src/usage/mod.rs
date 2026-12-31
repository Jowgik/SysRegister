//! One append-only usage ledger per product, shared by the host and the front (ADR 0008).
//!
//! Each source appends its own segment under the ledger's directory, one JSON line per event. Folding sums the events of
//! a period and derives awake and paused seconds from the host's wake and pause transitions; the same fold, over each UTC day
//! of the period, is the period's per-day history, derived at read time from the ledger and never stored. Monthly active users
//! are no segment of it: they are read from the record itself, the signed acts of a product's live walls
//! (`crate::answer::MONTHLY_ACTIVE_SOURCE`).
//!
//! This file is the index: each duty stands in a file of its own, and every name is offered here.

mod additive;
pub mod answered;
pub mod awake;
pub mod day_spans;
pub mod entry;
pub mod folded;
pub mod last_at;
pub mod ledger;
pub mod line;
mod period_folding;
mod reading;
mod recording;
pub mod requests;
pub mod segments;
pub mod source;
pub mod span;
mod span_folding;
pub mod totals;

pub use answered::Answered;
pub use awake::WakeState;
pub use day_spans::{MICROS_PER_DAY, day_spans};
pub use entry::Entry;
pub use folded::{Day, Folded};
pub use ledger::Ledger;
pub use line::Line;
pub use segments::Segments;
pub use source::Source;
pub use span::Span;
pub use totals::Totals;
