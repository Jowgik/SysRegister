//! One unit or node that breaks the version a move goes to, with what breaks.

use crate::kind_rules::suggest::breaks::Breaks;
use base::id::Uuid;

/// One unit or node of the wall that breaks the version a move goes to, with what breaks and what to change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub(super) unit: Uuid,
    pub(super) breaks: Breaks,
}

impl Suggestion {
    /// The suggestion for `unit`.
    #[must_use]
    pub const fn of(unit: Uuid, breaks: Breaks) -> Self {
        Self { unit, breaks }
    }

    /// The unit or the node it is for.
    #[must_use]
    pub const fn unit(&self) -> Uuid {
        self.unit
    }

    /// What breaks.
    #[must_use]
    pub const fn breaks(&self) -> &Breaks {
        &self.breaks
    }
}
