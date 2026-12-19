//! Says whether an act starts a unit or changes one.

/// Whether an act starts a unit or changes one already started: the two cases a kind judges a unit's facts by (`Held::checks`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Began {
    /// The act starts the unit: its facts begin it, the kind's first state among them.
    Started,
    /// The unit was started before the act, which changes it.
    Changed,
}
