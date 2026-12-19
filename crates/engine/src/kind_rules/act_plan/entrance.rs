//! Names how an act enters the wall's kinds.

use record::start::Under;

/// How an act enters the wall's kinds (design.md 4.4): by a primitive, by the wall's founding (an operation of the engine's own that
/// starts the first agent and the first grants), or by calling an operation kind the wall holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entrance {
    /// A primitive act: a start, a stated fact, a retraction, a join or a leave.
    Primitive,
    /// The wall's founding.
    Founding,
    /// A call of the operation kind the pin names.
    Calling(Under),
}
