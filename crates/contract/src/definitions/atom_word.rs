//! Is the atom of a kind as the file writes it.

use serde::Deserialize;
use unit::shelf::Class;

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

impl AtomWord {
    /// The engine's class of a kind of the atom.
    pub(crate) const fn class(&self) -> Class {
        match self {
            Self::Entity => Class::Entity,
            Self::Agent => Class::Agent,
            Self::Membership => Class::Membership,
            Self::Operation => Class::Operation,
            Self::Transaction => Class::Transaction,
            Self::Trigger => Class::Trigger,
        }
    }
}
