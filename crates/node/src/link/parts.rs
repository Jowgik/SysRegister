//! What the act takes of its one request.

use crate::change::Changes;
use crate::node_unit::Node;
use crate::state::State;

/// What the act takes of its one request: the membership changes made of the changes its roster numbered, the nodes it began
/// and the later versions of the nodes whose facts it changed. Made only by `Linked::into_parts`, so the numbered changes stay
/// in this crate and the three parts stay of one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parts<F> {
    pub(super) changes: Changes,
    pub(super) nodes: Vec<Node<F>>,
    pub(super) changed: Vec<State<F>>,
}

impl<F> Parts<F> {
    /// The membership changes of the act's transaction.
    #[must_use]
    pub const fn changes(&self) -> &Changes {
        &self.changes
    }

    /// The nodes the request began.
    #[must_use]
    pub fn nodes(&self) -> &[Node<F>] {
        &self.nodes
    }

    /// The later versions of the nodes whose facts the request changed.
    #[must_use]
    pub fn changed(&self) -> &[State<F>] {
        &self.changed
    }
}
