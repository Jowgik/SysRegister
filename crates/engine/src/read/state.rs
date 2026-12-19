//! A unit's state at a version.

use base::fact::FactValue;
use base::id::Uuid;
use std::collections::BTreeMap;

/// A unit's state at a version, rebuilt from its chain's prefix ending at that version: each fact by its last stance (an asserted
/// fact with its value; one never stated or taken back is not held) and each holding by its net, the sum of its lines' amounts. It
/// is made only by `rebuilt`, from the rows, so no stored copy of state is answered (docs/design/business-date.md, step 8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    pub(super) facts: BTreeMap<Uuid, FactValue>,
    pub(super) holdings: BTreeMap<Uuid, i64>,
}

impl State {
    /// The facts in force, each asserted with its value, by attribute. A sensitive value is the sealed bytes its row holds.
    #[must_use]
    pub const fn facts(&self) -> &BTreeMap<Uuid, FactValue> {
        &self.facts
    }

    /// The net of each holding, by measure.
    #[must_use]
    pub const fn holdings(&self) -> &BTreeMap<Uuid, i64> {
        &self.holdings
    }
}
