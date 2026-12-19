//! The transaction atom's tables: transactions, their paths and their facts.

pub mod fact;
pub mod names;
mod outcome_cells;
mod outcome_check;
mod outcome_columns;
mod outcome_reading;
pub mod path;
mod row;

pub use names::{Column, Constraint};
