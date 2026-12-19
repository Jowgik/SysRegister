//! The names of the ids a key asks.

/// The three ids a key is made with, each by its own name (founder-rulings.md#atoms-and-units: "calls take the unit, never a
/// bare id"), as a claim asks its ids (`crate::claim::Named`): the origin's id and the key's own id given in each
/// other's places do not compile, and an id left unnamed is a match with an arm missing (E0004).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyNamed {
    /// The origin the key signs for.
    Origin,
    /// The key's own id.
    Id,
    /// The agent the key belongs to: a claim signed under it may name no other agent (design.md E1).
    Agent,
}
