//! Whether a fact on the wire is asserted or taken back.

use record::fact::Stance;
use serde::Deserialize;

/// Whether a fact is asserted or taken back.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StanceBody {
    Assert,
    Retract,
}

impl StanceBody {
    /// The record unit's stance.
    pub(super) const fn stance(&self) -> Stance {
        match self {
            Self::Assert => Stance::Assert,
            Self::Retract => Stance::Retract,
        }
    }
}
