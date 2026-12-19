//! Says who asserted a unit's current fact of an attribute.

use base::id::Uuid;

/// Who asserted a unit's current fact of an attribute (`Standing::agent_of`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssertedBy {
    /// The agent of the trigger of the act that asserted it.
    Agent(Uuid),
    /// No row of the attribute was ever written for the unit.
    NeverStated,
    /// Its last row takes the attribute back.
    TakenBack,
    /// The trigger of the act that asserted it is held out of memory: its row failed its tag or the seal.
    TriggerHeldOut,
}
