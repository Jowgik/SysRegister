//! The keyed read (ADR 0004; founder-rulings.md#cell-and-scale, 2026-12-01: "yes. put an agent on it. don't create chokepoints"): the
//! statements that filter, order and page the units of a kind by the current value of their facts, and the indexes they read by.
//! A page reads its own rows, so a kind of many units costs a page no more than a kind of few. The engine runs each statement and
//! reads its rows as it reads any; nothing here changes a row or adds a column.

pub mod key;
pub mod page;
