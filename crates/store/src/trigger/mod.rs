//! The trigger atom's tables: triggers, their facts, the origins' keys and their ends, and the statements of the steps that
//! changed the triggers table after step 5.

mod claim_cells;
mod custom_cell;
pub mod fact;
pub mod key;
pub mod names;
mod row;
mod source_cells;
mod source_check;
mod source_columns;
mod steps;
pub mod write_set;

pub use names::{Column, Constraint};
pub use write_set::{rows, rows_into};
