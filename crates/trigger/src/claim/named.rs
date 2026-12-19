//! The names of the ids a claim asks.

/// The ids a claim names besides its origin, each by its own name (founder-rulings.md#atoms-and-units: "calls take the
/// unit, never a bare id"): a claim asks each id of its caller by its name, never by its place in a list, so two ids given
/// in each other's places do not compile, and an id left unnamed is a match with an arm missing (E0004).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Named {
    /// The wall the trigger belongs to.
    Wall,
    /// The trigger's id.
    Id,
    /// The agent it names.
    Agent,
    /// The action it names.
    Action,
}
