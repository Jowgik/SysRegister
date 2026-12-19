//! The operation an act calls (docs/design.md, section 4.1: "Unit operations are the primitives: start, state or retract a
//! fact, join, leave. Value moves only by paths."; section 4.2: "One operation at any level is one act"). At the atoms the
//! operations are the unit primitives, one closed set, numbered once. An act calls exactly one, and the grant an act needs
//! (section 4.5) is the grant for that operation. The level an act entered by is one closed set too; only the unit level
//! exists at the atoms.
//!
//! Both are stored as their numbers and read back by the one table (`numbered!`), never as text.

pub mod called;
pub mod level;
pub mod primitive;

pub use called::Called;
pub use level::Level;
pub use primitive::Operation;
