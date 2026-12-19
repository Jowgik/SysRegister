//! The tables of the ends of declarations, written once for every kind of declaration: their names, their columns and the
//! statement that creates each. The reads of a kind of declaration and how an end row is written are the engine's
//! (`engine::declaration::stored`).

mod creating;
pub mod end_column;
pub mod ends;

pub use end_column::EndColumn;
pub use ends::Ends;
