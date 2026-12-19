//! What a context holds of the holdings the act leaves.

use base::id::Uuid;
use std::collections::BTreeMap;

/// What the context holds of the holdings the act leaves: none given, or each keyed by the unit and the measure.
#[derive(Debug, Clone)]
pub enum Holdings {
    /// The context was given no holdings: an operand that reads one is refused with `HoldingsNotGiven`.
    Unknown,
    /// What each unit holds in each measure, keyed by the unit and the measure.
    Known(BTreeMap<(Uuid, Uuid), i64>),
}
