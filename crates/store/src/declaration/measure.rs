//! The measure declarations table: its names, its columns and the statement that creates it. A measure declaration and how
//! its row is written and read back are the engine's (`engine::declaration::measure`).

mod creating;
pub mod names;

pub use names::MeasureColumn;
