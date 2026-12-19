//! Says whether a kind's units have a state.

use base::id::Uuid;

/// Whether a kind's units or nodes have a state (`Held::state`): the attribute it is stated by, or none for a kind with no state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StateOf {
    /// The state is stated by this attribute.
    By(Uuid),
    /// The kind's units have no state: an operation, a transaction or a trigger kind.
    Stateless,
}
