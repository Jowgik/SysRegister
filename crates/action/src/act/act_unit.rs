//! What an act holds.

use crate::action_unit::Action;
use crate::node::Row as NodeRow;
use ::node::change::Changes;
use ::node::fact::Checked;
use ::node::link::Parts;
use ::node::member::Member;
use ::node::{Node, State as NodeState};
use record::path::Path;
use transaction::Transaction;
use transaction::outcome::{Cause, Outcome};
use trigger::Trigger;

/// An act: its trigger, its node, its one action and its one transaction, with the membership changes of the act's
/// transaction. It is made only by `begin`, so a node begun apart from its act, or an act with a second round, cannot be
/// built. `F` is the checked fact its nodes state: the engine's wall writer gives its own, which only its declaration check
/// makes (founder-rulings.md, Decided 2026-11-15d, (6)).
#[derive(Debug, PartialEq, Eq)]
pub struct Act<C, F> {
    pub(super) trigger: Trigger,
    pub(super) node: Node<F>,
    pub(super) act_node: NodeRow<C>,
    pub(super) action: Action,
    pub(super) transaction: Transaction<C>,
    pub(super) linked: Parts<F>,
    pub(super) members: Vec<Member>,
}

impl<C: Cause, F: Checked> Act<C, F> {
    /// The act's trigger.
    #[must_use]
    pub const fn trigger(&self) -> &Trigger {
        &self.trigger
    }

    /// The act's node.
    #[must_use]
    pub const fn node(&self) -> &Node<F> {
        &self.node
    }

    /// The act node's record: the operation it called and the level it entered by.
    #[must_use]
    pub const fn record(&self) -> &NodeRow<C> {
        &self.act_node
    }

    /// The members of the act's node, derived from the act and written as no row: its trigger, its action, its transaction
    /// and each unit its transaction changed.
    #[must_use]
    pub fn members(&self) -> &[Member] {
        &self.members
    }

    /// The act's action.
    #[must_use]
    pub const fn action(&self) -> &Action {
        &self.action
    }

    /// The act's transaction.
    #[must_use]
    pub const fn transaction(&self) -> &Transaction<C> {
        &self.transaction
    }

    /// What the act came to: its transaction's outcome, held once.
    #[must_use]
    pub fn outcome(&self) -> Outcome<C> {
        self.transaction.header().outcome()
    }

    /// The act's paths; none for a refused act.
    #[must_use]
    pub fn paths(&self) -> &[Path] {
        self.transaction.paths()
    }

    /// The act's membership changes, the act's own first.
    #[must_use]
    pub const fn changes(&self) -> &Changes {
        self.linked.changes()
    }

    /// The nodes the act's request began, besides the act's own.
    #[must_use]
    pub fn nodes(&self) -> &[Node<F>] {
        self.linked.nodes()
    }

    /// The later versions of the nodes whose facts the act changed, each after its node's last version.
    #[must_use]
    pub fn changed(&self) -> &[NodeState<F>] {
        self.linked.changed()
    }
}
