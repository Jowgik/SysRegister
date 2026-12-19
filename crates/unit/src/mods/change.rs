//! One thing a mod does to its kind.

/// One thing a mod does to its kind.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Change {
    /// The mod adds a state, rule, fact or effect the kind lacks.
    Adds,
    /// The mod allows less than the kind.
    Tightens,
    /// The mod allows more than the kind.
    Loosens,
}
