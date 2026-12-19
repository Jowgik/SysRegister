//! A unit or a node a command changes.

use crate::command::fact_ask::FactAsk;
use base::id::Uuid;

/// What a change names: a record unit, or a structural node, whose facts change by State and Retract as a unit's do
/// (founder-rulings.md, Decided 2026-11-14b, C).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Changed {
    /// A record unit of the wall.
    Unit(Uuid),
    /// A structural node of the wall, never an act's node.
    Node(Uuid),
}

/// A unit or a node the transaction changes: the facts it states or takes back. A change has no line of value: a unit's
/// holding changes only by the paths of the transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changing {
    pub(super) changed: Changed,
    pub(super) facts: Vec<FactAsk>,
}

impl Changing {
    /// A change of the unit `unit` asked, with no fact yet.
    #[must_use]
    pub const fn new(unit: Uuid) -> Self {
        Self { changed: Changed::Unit(unit), facts: Vec::new() }
    }

    /// A change of the structural node `node` asked, with no fact yet.
    #[must_use]
    pub const fn node(node: Uuid) -> Self {
        Self { changed: Changed::Node(node), facts: Vec::new() }
    }

    /// What the change names.
    pub(crate) fn changed(&self) -> Changed {
        self.changed.clone()
    }

    /// The facts the change states or takes back, in the order asked.
    pub(crate) fn facts(&self) -> &[FactAsk] {
        &self.facts
    }
}
