//! The tables of an origin's keys: a key row, never updated or deleted, and the row that ends it.

pub mod end_names;
mod end_row;
pub mod names;
mod row;

pub use end_names::{EndColumn, EndConstraint};
pub use names::{KeyColumn, KeyConstraint};
