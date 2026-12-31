//! Recomputes each atom of a commit, but its versions, from the atom's stored rows.

use super::grouped::Grouped;
use super::recomputed::Recomputed;
use super::rows::Rows;
use crate::refusal::Refusal;
use base::fact::Fact;
use base::mark::Read;
use node::Node;
use node::change::Changes as Memberships;
use record::path::Path;
use record::version;
use seal::table::Table as SealTable;
use seal::verify::Observed;
use transaction::Header;
use transaction::Transaction;
use transaction::Trigged;
use transaction::path::Row;

impl Rows {
    /// A transaction's memberships as the rows recompute them, each row as stored: when the node unit refuses the rows
    /// together, each is refused.
    pub(super) fn memberships_into(&self, header: &Header<crate::cause::Cause, Read>, seen: &mut Observed<Refusal>) -> Result<(), Refusal> {
        // The leaves are sealed in line order, and the store gives rows in the order of whichever index it scans: each row is
        // paired with its recomputed leaf by line, never by the place the store happened to give it.
        let mut rows = self.memberships.under(&header.id())?.to_vec();
        rows.sort_by_key(node::change::Change::<Read>::line);
        let recomputed: Vec<Recomputed> = match Memberships::assemble(header.wall(), header.id(), rows.clone()) {
            Ok(whole) => whole.as_slice().iter().map(|change| Recomputed::To(change.leaf())).collect(),
            Err(refusal) => rows.iter().map(|_row| Recomputed::refused(Refusal::Node(refusal.clone()))).collect(),
        };
        for (row, made) in rows.iter().zip(recomputed) {
            made.tell(SealTable::Memberships, row.leaf(), seen);
        }
        Ok(())
    }

    /// The action a transaction made (found by its transaction, not by a membership), as its rows recompute it.
    pub(super) fn act_into(&self, header: &Header<crate::cause::Cause, Read>, seen: &mut Observed<Refusal>) -> Result<(), Refusal> {
        for action in self.actions.under(&header.id())? {
            let facts: Vec<Fact> = self.action_facts.under(&action.id())?.iter().cloned().map(action::fact::Row::<Read>::into_fact).collect();
            let made = match action.clone().assemble(facts) {
                Ok(whole) => Recomputed::To(whole.leaf()),
                Err(refusal) => Recomputed::refused(Refusal::Action(refusal)),
            };
            made.tell(SealTable::Actions, action.leaf(), seen);
        }
        Ok(())
    }

    /// Each node whose first version the transaction made, as its rows recompute it: the node an act begins and a node a
    /// request begins are read by this one path.
    pub(super) fn nodes_into(&self, header: &Header<crate::cause::Cause, Read>, seen: &mut Observed<Refusal>) -> Result<(), Refusal> {
        // The nodes of a commit are a set: their leaves are sealed in the order of the nodes' ids, whatever order the store gives.
        let mut begun_here: Vec<&node::VersionRow<Read>> =
            self.node_versions_by_transaction.under(&header.id())?.iter().filter(|row| row.version() == version::FIRST).collect();
        begun_here.sort_by_key(|row| row.node());
        for begun in begun_here {
            for node in self.nodes.under(&begun.node())? {
                let facts = self.node_facts.under(&(node.id(), version::FIRST))?.to_vec();
                let made = match Node::assemble(node.clone(), begun.clone(), facts) {
                    Ok(whole) => Recomputed::To(whole.leaf()),
                    Err(refusal) => Recomputed::refused(Refusal::Node(refusal)),
                };
                made.tell(SealTable::Nodes, begun.leaf(), seen);
            }
        }
        Ok(())
    }

    /// One trigger as its row recomputes it.
    pub(super) fn trigger_into(&self, trigger: &trigger::Row<'_, Read>, seen: &mut Observed<Refusal>) -> Result<(), Refusal> {
        let facts: Vec<Fact> = self.trigger_facts.under(&trigger.id())?.iter().cloned().map(trigger::fact::Row::<Read>::into_fact).collect();
        let recomputed = match trigger.recomputed(facts) {
            Ok(leaf) => Recomputed::To(leaf),
            Err(refusal) => Recomputed::refused(Refusal::Trigger(refusal)),
        };
        recomputed.tell(SealTable::Triggers, trigger.stored_leaf(), seen);
        Ok(())
    }

    /// One transaction as its header, its paths and its facts recompute it.
    pub(super) fn transaction_into(&self, header: &Header<crate::cause::Cause, Read>, seen: &mut Observed<Refusal>) -> Result<(), Refusal> {
        let rows: Vec<Path> = self.paths.under(&header.id())?.iter().cloned().map(Row::<Read>::into_path).collect();
        let facts: Vec<Fact> = self.transaction_facts.under(&header.id())?.iter().cloned().map(transaction::fact::Row::<Read>::into_fact).collect();
        let recomputed = match self.triggers.under(&header.trigger())?.first() {
            Some(named) => match named.clone().checked(self.trigger_facts.under(&named.id())?.iter().cloned().map(trigger::fact::Row::<Read>::into_fact).collect()) {
                Ok(trigger) => match Transaction::<crate::cause::Cause, Read>::assemble(header.clone(), &Trigged::stored(&trigger), rows, facts) {
                    Ok(whole) => Recomputed::To(whole.leaf()),
                    Err(refusal) => Recomputed::refused(Refusal::Transaction(refusal)),
                },
                Err(refusal) => Recomputed::refused(Refusal::Trigger(refusal)),
            },
            None => Recomputed::Refused(Refusal::StoredTriggerGone),
        };
        recomputed.tell(SealTable::Transactions, header.leaf(), seen);
        Ok(())
    }
}
