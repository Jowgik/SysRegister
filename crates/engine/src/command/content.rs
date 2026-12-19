//! The content of one act.

use crate::command::act_fact::{ActFact, ActFacts};
use crate::command::changing::Changing;
use crate::command::declare::Declare;
use crate::command::end::End;
use crate::command::erasing::Erasing;
use crate::command::expanded::Expanded;
use crate::command::founds::Founds;
use crate::command::keying::Keying;
use crate::command::reading::Reading;
use crate::command::realized::Realized;
use crate::command::starting::Starting;
use crate::grant::{Clauses, Naming};
use action::operation::Operation;
use base::id::{self, Uuid};
use node::link::Asked;
use record::path::Move;
use std::collections::BTreeMap;

/// One content of an act: its transaction's id, its reason and its paths, and the record rows the transaction produces. The
/// paths are the only thing that moves value.
#[derive(Debug, Clone)]
pub struct Content {
    /// The nodes the starts' links expand to, each also among the nodes `links` begins.
    pub(super) expanded: Vec<Expanded>,
    pub(super) transaction: Uuid,
    pub(super) reason: String,
    pub(super) moves: Vec<Move>,
    pub(super) starts: Vec<Starting>,
    pub(super) changes: Vec<Changing>,
    pub(super) declarations: Vec<Declare>,
    pub(super) endings: Vec<End>,
    pub(super) keyings: Vec<Keying>,
    pub(super) action_facts: ActFacts,
    pub(super) transaction_facts: ActFacts,
    pub(super) links: Asked,
    /// The grant each node the content begins gives, keyed by the node.
    pub(super) grants: BTreeMap<Uuid, (Operation, Clauses)>,
    pub(super) founds: Founds,
    pub(super) calling: Realized<Naming>,
    pub(super) reads: Vec<Reading>,
    pub(super) transaction_under: Realized<record::start::Under>,
    pub(super) erasing: Erasing,
}

impl Content {
    /// A content: its reason and its paths, with no record row yet. The transaction's id is issued now, by the engine, never
    /// given by a caller (founder-rulings.md#atoms-and-units); `transaction` reads it back.
    #[must_use]
    pub(crate) fn new(reason: String, moves: Vec<Move>) -> Self {
        Self::of_transaction(id::issue(), reason, moves)
    }

    pub(super) const fn of_transaction(transaction: Uuid, reason: String, moves: Vec<Move>) -> Self {
        Self {
            expanded: Vec::new(),
            transaction,
            reason,
            moves,
            starts: Vec::new(),
            changes: Vec::new(),
            declarations: Vec::new(),
            endings: Vec::new(),
            keyings: Vec::new(),
            action_facts: ActFacts::Unstated,
            transaction_facts: ActFacts::Unstated,
            links: Asked::none(),
            grants: BTreeMap::new(),
            transaction_under: Realized::Generic,
            founds: Founds::Not,
            calling: Realized::Generic,
            reads: Vec::new(),
            erasing: Erasing::Unlisted,
        }
    }

    /// The erasures the content makes, none when it makes none or has no list (ADR 0012 step 2).
    pub(crate) fn erasures(&self) -> &[crate::keys::Erasure] {
        self.erasing.erasures()
    }

    /// The nodes the starts' links expand to.
    pub(crate) fn expansions(&self) -> &[Expanded] {
        &self.expanded
    }

    /// The memberships the content asks.
    pub(crate) const fn links(&self) -> &Asked {
        &self.links
    }

    /// The operation the node `node` the content begins grants, when it is a grant node.
    pub(crate) fn grants(&self, node: Uuid) -> Option<Operation> {
        self.grants.get(&node).map(|(operation, _scope)| operation.clone())
    }

    /// The kind the content's transaction is realized under: the one it names, or the generic Transaction kind.
    pub(crate) const fn transaction_kind_named(&self) -> Realized<&record::start::Under> {
        self.transaction_under.as_ref()
    }

    /// The attributes of the facts the transaction states.
    pub(crate) fn transaction_attributes(&self) -> Vec<Uuid> {
        self.transaction_facts.stated().map(ActFact::attribute).collect()
    }

    /// The id of the transaction the content asks for.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.transaction
    }

    /// What the act is to its wall: an act of a founded wall, or its founding act with the automation agent it starts, the agent whose
    /// act a fired trigger is (founder, 2026-11-19: "the wall's automation agent, granted at founding").
    pub(crate) fn founding(&self) -> Founds {
        self.founds.clone()
    }

    /// Why the content is asked.
    pub(crate) fn reason(&self) -> &str {
        &self.reason
    }

    /// The paths the content's transaction moves, in the order asked.
    pub(crate) fn moves(&self) -> &[Move] {
        &self.moves
    }

    /// The units the content starts, in the order asked.
    pub(crate) fn starts(&self) -> &[Starting] {
        &self.starts
    }

    /// The units the content changes, in the order asked.
    pub(crate) fn changes(&self) -> &[Changing] {
        &self.changes
    }

    /// The facts the content's action states.
    pub(crate) const fn action_facts(&self) -> &ActFacts {
        &self.action_facts
    }

    /// The facts the content's transaction states.
    pub(crate) const fn transaction_facts(&self) -> &ActFacts {
        &self.transaction_facts
    }

    /// The declarations the content makes, in the order asked.
    pub(crate) fn declarations(&self) -> &[Declare] {
        &self.declarations
    }

    /// The declarations the content ends, in the order asked.
    pub(crate) fn endings(&self) -> &[End] {
        &self.endings
    }

    /// The key changes the content makes.
    pub(crate) fn keyings(&self) -> &[Keying] {
        &self.keyings
    }

    /// Whether the content moves value: it has a path. Value moves only by paths.
    #[must_use]
    pub fn moves_value(&self) -> bool {
        !self.moves.is_empty()
    }
}
