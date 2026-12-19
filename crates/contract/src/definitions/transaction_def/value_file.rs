//! Is what an entity kind says of the value its units hold, as the file writes it.

use record::value::{Permit, Sides};
use serde::Deserialize;

/// What an entity kind says of the value its units hold, as the file writes it: the two sides and the measures.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValueFile {
    /// Whether a unit of the kind may go below zero.
    owe: bool,
    /// Whether a unit of the kind may go above zero.
    hold: bool,
    /// The measures a unit of the kind may hold value in, each named as a currency is.
    pub(super) measures: Vec<String>,
}

impl ValueFile {
    /// The two sides the kind declares.
    pub(super) const fn sides(&self) -> Sides {
        Sides::declare(Self::permit(self.owe), Self::permit(self.hold))
    }

    /// The permit a yes or a no stands for.
    const fn permit(allowed: bool) -> Permit {
        if allowed { Permit::Allowed } else { Permit::Refused }
    }
}
