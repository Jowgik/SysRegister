//! The act nodes table: one row beside the node of each act, holding its transaction, what it called, its level and the grant
//! it used.

pub mod names;
pub mod row;

pub use names::{Column, Constraint};
