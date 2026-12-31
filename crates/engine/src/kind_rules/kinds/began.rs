//! Says whether an act starts a unit or changes one.

use base::fact::FactValue;
use base::id::Uuid;
use std::collections::BTreeMap;

/// Whether an act starts a unit, changes one already started, or does both: the cases a kind judges a unit's facts by (`Held::checks`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Began {
    /// The act starts the unit: its facts begin it, the kind's first state among them.
    Started,
    /// The act starts the unit with these facts, which begin it, and then changes it: its facts after the act are those the change left.
    StartedThenChanged(BTreeMap<Uuid, FactValue>),
    /// The unit was started before the act, which changes it.
    Changed,
}
