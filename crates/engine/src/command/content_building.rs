//! A content built step by step.

use crate::command::act_fact::ActFact;
use crate::command::changing::Changing;
use crate::command::content::Content;
use crate::command::expanded::Expanded;
use crate::command::realized::Realized;
use crate::command::starting::Starting;
use crate::grant::Clauses;
use action::operation::Operation;
use base::id::Uuid;
use node::link::{Beginning, Held, Meeting};
use record::path::Move;

impl Content {
    /// `member` joins `node` in this content's transaction (founder-rulings.md#transaction, rule 1: a transaction changes a membership). Both are
    /// units the caller holds, never bare ids.
    #[must_use]
    pub fn joining(mut self, member: &impl Held, node: &impl Meeting) -> Self {
        self.links = self.links.joining(member, node);
        self
    }

    /// `member` leaves `node` in this content's transaction. A leave is a new row; the join it ends stays.
    #[must_use]
    pub fn leaving(mut self, member: &impl Held, node: &impl Meeting) -> Self {
        self.links = self.links.leaving(member, node);
        self
    }

    /// The content begins this node, its first member and the others joining it in the same transaction.
    #[must_use]
    pub fn beginning(mut self, node: Beginning) -> Self {
        self.links = self.links.beginning(node);
        self
    }

    /// The content begins `node`, which the link of a start expands to: it joins `target`, a unit that must be of the kind `kind`.
    #[must_use]
    pub(crate) fn expanding(mut self, node: Beginning, target: Uuid, kind: &str) -> Self {
        self.expanded.push(Expanded { node: node.id(), target, kind: String::from(kind) });
        self.links = self.links.beginning(node);
        self
    }

    /// The content begins `node` as a grant node: its members hold the grant for `operation` (docs/design.md, 4.5) for as long
    /// as they are members. A grant node is a node with a `grant_nodes` row beside it, the engine's (`grant::Row`), written
    /// with the node.
    #[must_use]
    pub(crate) fn granting(mut self, node: Beginning, operation: Operation, scope: Clauses) -> Self {
        let _replaced = self.grants.insert(node.id(), (operation, scope));
        self.links = self.links.beginning(node);
        self
    }

    /// The content's action states this fact, checked by the writer against the wall's declaration of its attribute.
    #[must_use]
    pub fn action_stating(mut self, fact: ActFact) -> Self {
        self.action_facts = self.action_facts.with(fact);
        self
    }

    /// The content's transaction states this fact, checked by the writer against the wall's declaration of its attribute.
    #[must_use]
    pub fn transaction_stating(mut self, fact: ActFact) -> Self {
        self.transaction_facts = self.transaction_facts.with(fact);
        self
    }

    /// The content's transaction is realized under the transaction kind named `name` at `version`, which describes the facts it states.
    ///
    /// # Errors
    /// The abstract unit's refusal of a name a text column does not hold.
    pub fn transaction_under(mut self, name: &str, version: i64) -> Result<Self, record::refusal::Refusal> {
        self.transaction_under = Realized::Kind(record::start::Under::of(name, version)?);
        Ok(self)
    }

    /// The content starts this unit.
    #[must_use]
    pub fn starting(mut self, start: Starting) -> Self {
        self.starts.push(start);
        self
    }

    /// The content changes this unit.
    #[must_use]
    pub fn changing(mut self, change: Changing) -> Self {
        self.changes.push(change);
        self
    }

    /// The content moves value by this path: a call's expansion adds its paths so (`Naming::expand`).
    #[must_use]
    pub(crate) fn moving(mut self, path: Move) -> Self {
        self.moves.push(path);
        self
    }

    /// The content has `member` take `step` at `node`: a call's expansion adds its leaves so (`Naming::expand`).
    #[must_use]
    pub(crate) fn stepping(mut self, member: node::member::Member, node: Uuid, step: node::change::Step) -> Self {
        self.links = self.links.restored_step(member, node, step);
        self
    }
}
