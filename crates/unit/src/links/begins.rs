//! The state a link's node begins in.

/// The state of the node kind a link's node begins in: a state the declaration names, or none named. A link that names none is a
/// link the unit crate holds as a declaration, as it holds no node kind; a start that expands it is refused by the engine, which
/// begins no node in a state it was never given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Begins {
    /// The node begins in this state of its kind.
    In(String),
    /// The link names no state.
    Unnamed,
}
