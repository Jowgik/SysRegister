//! The fact declarations table, by its names, its columns and the statement that creates it, and the select of a unit's
//! current lines. A fact declaration and how its row is written and read back are the engine's
//! (`engine::declaration::fact`).

mod creating;
pub mod later;
pub mod lined;
pub mod named;
pub mod names;
mod selecting;

pub use later::Later;
pub use lined::Lined;
pub use named::Named;
pub use names::FactDeclarationColumn;
