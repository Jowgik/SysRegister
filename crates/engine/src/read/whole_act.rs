//! One act as the record holds it.

use crate::cause::Cause;
use seal::tree::Proof;

/// What the record holds of one transaction of a wall (`Walls::act_whole`): the act, or no transaction of that id. A case of its own, so
/// no caller reads an unknown transaction as an act with nothing in it.
#[derive(Debug, Clone)]
pub enum Recorded {
    /// The wall holds the transaction.
    Held(Box<ActWhole>),
    /// The wall holds no transaction of that id.
    Unknown,
}

/// The act node row of a transaction (design.md section 3: "Trigger, action, transaction, the grants used, the operation and level it
/// entered by"): written, or not written by this act.
#[derive(Debug, Clone)]
pub enum ActNode {
    /// The act node row the act wrote: what it called, the level it entered by and the grant it used.
    Written(action::node::Row<Cause, base::mark::Read>),
    /// The act wrote no act node row.
    Unwritten,
}

/// The block that seals a transaction: sealed, or not sealed yet.
#[derive(Debug, Clone)]
pub enum Sealing {
    /// The block that seals the transaction: its number in the wall, its head, the wall's root after it, and the root of the leaves its
    /// commit wrote in each table, which a changed version's proof leads to.
    Sealed(seal::block::Stored),
    /// No block seals the transaction yet.
    Unsealed,
}

/// A version an act made of a unit, with the proof of its leaf among the leaves the act's commit wrote in the unit versions table.
#[derive(Debug, Clone)]
pub struct Changed {
    pub(super) version: record::state::VersionRow<base::mark::Read>,
    pub(super) proof: Proof,
}

impl Changed {
    /// The version made: its unit, number, transaction, time and leaf.
    #[must_use]
    pub const fn version(&self) -> &record::state::VersionRow<base::mark::Read> {
        &self.version
    }

    /// The proof of the version's leaf among the leaves its commit wrote in the unit versions table.
    #[must_use]
    pub const fn proof(&self) -> &Proof {
        &self.proof
    }
}

/// One act as the record holds it, every part read by its transaction through the wall's predicate: its header (outcome, reason, time,
/// trigger and the kind version it is realized under, design.md 4.7), its act node row, the block that seals it, the versions it made
/// with their proofs, the fact rows it wrote, sealed as stored (a sensitive value is ciphertext; opening it is the reader's grant's), the
/// members it joined and took out, and the lines of value it moved. Its size is bounded by the act ceiling (design.md section 6).
/// Made only by `Walls::act_whole`.
#[derive(Debug, Clone)]
pub struct ActWhole {
    pub(super) header: transaction::Header<Cause, base::mark::Read>,
    pub(super) node: ActNode,
    pub(super) sealing: Sealing,
    pub(super) changed: Vec<Changed>,
    pub(super) facts: Vec<record::fact::FactRow<base::mark::Read>>,
    pub(super) memberships: Vec<node::change::Change<base::mark::Read>>,
    pub(super) holdings: Vec<record::value::HoldingRow<base::mark::Read>>,
}

impl ActWhole {
    /// The transaction's header.
    #[must_use]
    pub const fn header(&self) -> &transaction::Header<Cause, base::mark::Read> {
        &self.header
    }

    /// The act node row the act wrote, or none.
    #[must_use]
    pub const fn node(&self) -> &ActNode {
        &self.node
    }

    /// The block that seals the act, or none yet.
    #[must_use]
    pub const fn sealing(&self) -> &Sealing {
        &self.sealing
    }

    /// The versions the act made, in the order its commit sealed them, each with its proof.
    #[must_use]
    pub fn changed(&self) -> &[Changed] {
        &self.changed
    }

    /// The fact rows the act wrote, as stored, in their lines' order.
    #[must_use]
    pub fn facts(&self) -> &[record::fact::FactRow<base::mark::Read>] {
        &self.facts
    }

    /// The membership rows the act wrote, each a join or a leave, in their lines' order.
    #[must_use]
    pub fn memberships(&self) -> &[node::change::Change<base::mark::Read>] {
        &self.memberships
    }

    /// The lines of value the act wrote, each of one unit in one measure, in their lines' order.
    #[must_use]
    pub fn holdings(&self) -> &[record::value::HoldingRow<base::mark::Read>] {
        &self.holdings
    }
}
