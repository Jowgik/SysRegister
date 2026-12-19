//! Is the atom of a kind as the file writes it.

use serde::Deserialize;

/// The atom of a kind as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AtomWord {
    /// A unit with facts and a state.
    Entity,
    /// A unit that signs acts.
    Agent,
    /// A node whose members are held in counts.
    Membership,
    /// An operation.
    Operation,
    /// A transaction.
    Transaction,
    /// A trigger.
    Trigger,
}
