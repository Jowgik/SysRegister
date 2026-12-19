//! The wall's automation agent.

use crate::timed::refusal::Refusal;
use base::id::Uuid;

/// The wall's automation agent, which acts every firing of a caused kind: the one its founding act started, or none started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Automation {
    /// The agent the founding act started.
    Agent(Uuid),
    /// The founding act started none: no caused kind can be declared.
    Unstarted,
}

impl Automation {
    /// The agent, for a firing to act by.
    ///
    /// # Errors
    /// `NoAutomationAgent` when the founding started none.
    pub const fn agent(&self) -> Result<Uuid, Refusal> {
        match self {
            Self::Agent(agent) => Ok(*agent),
            Self::Unstarted => Err(Refusal::NoAutomationAgent),
        }
    }
}
