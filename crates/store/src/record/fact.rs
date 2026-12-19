//! The facts table (founder-rulings.md#what-jowgik-is, 2026-11-13: the store above the atoms): its columns, its row and its
//! lookup, built by sea-query. The record atom holds the fact; this module only stores it and reads it back.

mod lookup;
pub mod names;
mod row;

pub use names::FactColumn;
