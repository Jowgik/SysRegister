//! One act a trigger kind causes.

use crate::timed::reading::Reading;
use base::id::Uuid;
use trigger::source::Caused;
use unit::triggers::Call;

/// One act a kind causes, not yet a command: the cause, which firing of the kind it is, the wall's automation agent that acts it,
/// what it calls, the one unit it fires on and what it read of that unit. Made only by `Timed`, so no firing is built without its
/// cause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Firing {
    pub(super) caused: Caused,
    pub(super) number: i64,
    pub(super) agent: Uuid,
    pub(super) call: Call,
    /// The unit the firing fires on: the argument of the operation's unit parameter.
    pub(super) unit: Uuid,
    /// What the firing read of the unit: when the unit lacks a fact the call names the act is made all the same and refused with
    /// `FactMissing` (JG1414) by `Timed::admit`, recorded, so a unit is never skipped without a trace and no value is made up for it.
    pub(super) reading: Reading,
}

impl Firing {
    /// The wall's automation agent, whose act the firing is.
    #[must_use]
    pub const fn agent(&self) -> Uuid {
        self.agent
    }

    /// The unit the firing fires on.
    #[must_use]
    pub const fn unit(&self) -> Uuid {
        self.unit
    }

    /// What caused the act.
    #[must_use]
    pub const fn caused(&self) -> &Caused {
        &self.caused
    }

    /// Which firing of its kind this is, from 1.
    #[must_use]
    pub const fn number(&self) -> i64 {
        self.number
    }
}
