//! One version of a node's state.

use crate::fact::Statement;
use crate::version_row::VersionRow;
use base::mark::{Lent, Read};

/// One version of a node's state: the facts it asserts or takes back, in attribute order, each attribute once. `F` is the
/// fact it states: the writer's checked fact for a version it makes (`following`), the stored fact for one read back
/// (`assemble`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State<F, M = Lent> {
    pub(crate) version: VersionRow<M>,
    pub(crate) facts: Vec<Statement<F>>,
}

impl<F: Clone, M> State<F, M> {
    /// The version as the store holds it once written: its rows read, never lent again.
    #[must_use]
    pub fn kept(&self) -> State<F, Read> {
        State { version: self.version.kept(), facts: self.facts.clone() }
    }
}

impl<F, M> State<F, M> {
    /// The version row.
    #[must_use]
    pub const fn version(&self) -> &VersionRow<M> {
        &self.version
    }

    /// The facts this version asserts or takes back, in attribute order.
    #[must_use]
    pub fn facts(&self) -> &[Statement<F>] {
        &self.facts
    }
}
