//! Says what a unit holds in a measure.

/// What a unit holds in a measure (`Standing::holding_of`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InMeasure {
    /// The balance it holds there.
    Holds(i64),
    /// No leg ever landed on it in the measure.
    NeverOpened,
}
