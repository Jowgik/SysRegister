//! What a node begun is.

use crate::fact::{Checked, Statement};
use crate::header::Header;
use crate::state::State;
use base::fact::Fact;
use base::mark::{Lent, Read};

/// A node begun: its row and its first version. `F` is the fact it states, as for its `State`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node<F, M = Lent> {
    pub(crate) header: Header<M>,
    pub(crate) state: State<F, M>,
}

impl<F: Clone, M> Node<F, M> {
    /// The node as the store holds it once written: its rows read, never lent again.
    #[must_use]
    pub fn kept(&self) -> Node<F, Read> {
        Node { header: self.header.kept(), state: self.state.kept() }
    }
}

impl<F: Checked, M> Node<F, M> {
    /// The node as the store holds it once written, its facts as stored facts: what `assemble` gives back of its rows.
    #[must_use]
    pub fn stored_form(&self) -> Node<Fact, Read> {
        Node { header: self.header.kept(), state: self.state.stored_form() }
    }
}

impl<F, M> Node<F, M> {
    /// The node's row.
    #[must_use]
    pub const fn header(&self) -> &Header<M> {
        &self.header
    }

    /// The first version.
    #[must_use]
    pub const fn state(&self) -> &State<F, M> {
        &self.state
    }

    /// The first version's facts, in attribute order.
    #[must_use]
    pub fn facts(&self) -> Vec<&F> {
        self.state.facts.iter().map(Statement::fact).collect()
    }

    /// The leaf of the first version.
    #[must_use]
    pub const fn leaf(&self) -> [u8; 32] {
        self.state.version.leaf
    }
}
