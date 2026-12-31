//! What meets at a node.

use super::atom::Atom;
use base::id::Uuid;

/// What meets at a node, by the unit it is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Member {
    /// A record unit.
    Record(Uuid),
    /// A trigger unit.
    Trigger(Uuid),
    /// An action unit.
    Action(Uuid),
    /// A transaction unit.
    Transaction(Uuid),
    /// A node unit: a node inside a node.
    Node(Uuid),
}

impl Member {
    /// The atom the member realizes.
    #[must_use]
    pub const fn atom(&self) -> Atom {
        match self {
            Self::Record(_) => Atom::Record,
            Self::Trigger(_) => Atom::Trigger,
            Self::Action(_) => Atom::Action,
            Self::Transaction(_) => Atom::Transaction,
            Self::Node(_) => Atom::Node,
        }
    }

    /// The member's id.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        match self {
            Self::Record(id) | Self::Trigger(id) | Self::Action(id) | Self::Transaction(id) | Self::Node(id) => *id,
        }
    }

    /// The member of `atom` with `id`: what the row's reference column of that atom names.
    #[must_use]
    pub const fn of(atom: &Atom, id: Uuid) -> Self {
        match atom {
            Atom::Record => Self::Record(id),
            Atom::Trigger => Self::Trigger(id),
            Atom::Action => Self::Action(id),
            Atom::Transaction => Self::Transaction(id),
            Atom::Node => Self::Node(id),
        }
    }
}
