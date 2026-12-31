//! The operation an act calls (docs/design.md, section 4.1: "Unit operations are the primitives: start, state or retract a
//! fact, join, leave. Value moves only by paths."; section 4.2: "One act may carry one operation or a mixed set of unit
//! primitives across units, applied whole or refused whole"). At the atoms the operations are the unit primitives, one closed
//! set, numbered once. An act calls one primitive or a mixed set, and the grant an act needs (section 4.5) is the grant of every
//! primitive operation it calls. The level an act entered by is one closed set too; only the unit level exists at the atoms.
//!
//! Both are stored as their numbers and read back by the one table (`numbered!`), never as text.

pub mod called;
pub mod level;
pub mod primitive;

pub use called::Called;
pub use level::Level;
pub use primitive::Operation;
