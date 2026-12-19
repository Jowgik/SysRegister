//! The contract between a unit and the store (founder-rulings.md#no-sql-and-strict-code, "the rules run in the Rust engine, and Postgres
//! stores what the engine writes"). A unit names its table and columns by its own enum, builds its table and its insert
//! with sea-query's typed builders, and reads its rows back through `Cells`; it never reaches the database. Only the
//! engine executes, and only an insert or a select: no unit and no engine path can update or delete a row (bar 1).

pub mod cell;
mod cell_bound;
mod cell_read_back;
mod cell_reading;
mod cells;
pub mod checks;
pub mod cover;
pub mod insert;
mod insert_building;
pub mod keep;
pub mod kind;
mod kind_column;
mod lends;
pub mod reach;
mod reaches;
mod reads;
pub mod row;
pub mod row_column;
pub mod row_order;
mod row_reading;
pub mod sealing;
pub mod shared;
mod sink;
mod sink_inserts;
mod stored_row;
pub mod tag_column;
mod tag_leaf;

pub use cell::Cell;
pub use cells::Cells;
pub use checks::{fact_type_known, from_first};
pub use cover::Cover;
pub use insert::Insert;
pub use keep::Keep;
pub use kind::Kind;
pub use lends::Lends;
pub use reach::Reach;
pub use reaches::Reaches;
pub use reads::Reads;
pub use row::Row;
pub use row_column::RowColumn;
pub use row_order::RowOrder;
pub use sealing::Sealing;
pub use sink::Sink;
pub use stored_row::Stored;
pub use tag_column::tagged;
pub use tag_leaf::Tagged;
