//! Declares the Agent kind of a wall's first agent.

use crate::founding::founder::Founder;
use crate::refusal::Refusal;
use crate::state::{STATE, State};
use base::id::Uuid;
use unit::access::Access;
use unit::agent::Agent;
use unit::records::Sensitivity;
use unit::shelf::{Shelf, Version};

/// The name of the Agent kind a founding declares, which a wall founded under its project takes from the project's sealed act of it
/// (`keys`).
pub const AGENT: &str = "Agent";

impl Founder {
    /// The Agent kind a founding of `wall` declares as its own project: its state, first `State::Active`, and no other fact.
    ///
    /// # Errors
    /// The kind unit's refusal of the kind.
    pub fn agent_kind(wall: Uuid) -> Result<Version<Agent>, Refusal> {
        let body = Agent::new(STATE, State::Active.text(), Sensitivity::NotSensitive, Access::Open)?;
        Ok(Shelf::<Agent>::of(wall).declared(AGENT, body)?.1)
    }
}
