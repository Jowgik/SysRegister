//! Is a wall's founding before it is signed.

use crate::founding::placing::Placing;
use crate::refusal::Refusal;
use base::id::Uuid;
use engine::command::Starting;
use engine::kind_rules::declaring::Declaring;
use unit::agent::Agent;
use unit::shelf::Version;

/// A wall's founding before it is signed: the wall, the Agent kind it declares and its first agent's start.
#[derive(Debug)]
pub struct Founder {
    pub(super) wall: Uuid,
    pub(super) kind: Version<Agent>,
    pub(super) first: Starting,
    pub(super) placing: Placing,
}

impl Founder {
    /// The founding of `wall`, its first agent's id issued now.
    ///
    /// # Errors
    /// The kind unit's refusal of the Agent kind; the abstract unit's of the start.
    pub fn of(wall: Uuid) -> Result<Self, Refusal> {
        let kind = Self::agent_kind(wall)?;
        let first = Starting::of_version(&kind)?;
        Ok(Self { wall, kind, first, placing: Placing::Itself })
    }

    /// The founding of `wall` under the project `project`, whose declaring act of its Agent kind, sealed, is `declaring`: the wall's first
    /// agent is of the project's Agent kind, and the founding moves to it, carrying the project's act.
    ///
    /// # Errors
    /// As `of`.
    pub fn under(wall: Uuid, project: Uuid, declaring: Declaring) -> Result<Self, Refusal> {
        Ok(Self { placing: Placing::Under { project, declaring: Box::new(declaring) }, ..Self::of(wall)? })
    }

    /// The first agent the founding starts: the agent its signer names.
    #[must_use]
    pub fn agent(&self) -> Uuid {
        self.first.unit()
    }
}
