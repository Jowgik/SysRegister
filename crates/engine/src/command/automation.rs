//! The wall's automation agent as its founding act states it.

use crate::command::starting::Starting;
use crate::grant::Clauses;
use action::operation::Operation;
use base::id::Uuid;
use std::collections::BTreeMap;

/// Whether a founding act starts the wall's automation agent (`Founding::automated_by`): none, or this one with its grants.
#[derive(Debug, Clone)]
pub enum Automating {
    /// The founding starts no automation agent.
    None,
    /// The founding starts this automation agent.
    Agent(Automation),
}

/// The wall's automation agent as its founding act states it (founder, 2026-11-07: "automation must have its own identity. one core
/// thing you missed is audited."; 2026-11-19: "the wall's automation agent, granted at founding"): an agent unit of its own, beside
/// the first agent, and the grants the founding states for it, each an operation and its scope. A fired trigger is this agent's act,
/// so its grant is checked like any act's and the audit names it. It holds no grant the founding does not state: there is no default
/// set, and a founding that states none gives it none. Made only by `new`, which takes the agent's start.
#[derive(Debug, Clone)]
pub struct Automation {
    pub(super) agent: Starting,
    pub(super) grants: BTreeMap<Operation, Clauses>,
}

impl Automation {
    /// The automation agent started by `agent`, granted nothing yet.
    #[must_use]
    pub const fn new(agent: Starting) -> Self {
        Self { agent, grants: BTreeMap::new() }
    }

    /// The id of the unit the automation agent is.
    #[must_use]
    pub const fn unit(&self) -> Uuid {
        self.agent.unit()
    }
}
