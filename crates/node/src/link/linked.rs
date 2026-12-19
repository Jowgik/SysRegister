//! What an act does to nodes once decided.

use super::parts::Parts;
use crate::change::{Changes, Numbered};
use crate::node_unit::Node;
use crate::refusal::Refusal;
use crate::state::State;
use base::id::Uuid;

/// What an act does to nodes once decided: the memberships its request asked (made only by `Asked::admit`), the nodes it
/// began, and the later versions of nodes whose facts it changed (founder-rulings.md, Decided 2026-11-14b, C: a node's facts
/// change after its start by State and Retract, each change a node version). Taken only by the act. `F` is the checked fact
/// the nodes state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linked<F> {
    pub(super) numbered: Vec<Numbered>,
    pub(super) nodes: Vec<Node<F>>,
    pub(super) changed: Vec<State<F>>,
}

impl<F> Linked<F> {
    /// No membership changed, no node begun and no node's facts changed.
    #[must_use]
    pub const fn none() -> Self {
        Self { numbered: Vec::new(), nodes: Vec::new(), changed: Vec::new() }
    }

    /// These decided memberships with the later versions of the nodes the act changes the facts of. A `State` is made only
    /// by `State::following`, after the node's last version, so no version here skips or forks a node's chain.
    #[must_use]
    pub fn changing(mut self, changed: Vec<State<F>>) -> Self {
        self.changed.extend(changed);
        self
    }

    /// The membership changes of the transaction `tx` of `wall`, made here from the changes this one request's roster
    /// numbered, the nodes begun and the nodes' later versions, apart: what the act takes (`Act::begin_linking`). The numbered
    /// changes never leave this crate, so the changes of two requests are never made one (`Changes::parse` is this crate's).
    ///
    /// # Errors
    /// The refusals of `Changes::parse`.
    pub fn into_parts(self, wall: Uuid, tx: Uuid) -> Result<Parts<F>, Refusal> {
        Ok(Parts { changes: Changes::parse(wall, tx, self.numbered)?, nodes: self.nodes, changed: self.changed })
    }

    /// Whether nothing is asked.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.numbered.is_empty() && self.nodes.is_empty() && self.changed.is_empty()
    }
}
