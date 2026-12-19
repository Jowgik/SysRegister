//! A developer's sandbox on a product, as the platform wall states it.

use super::stated::Stated;
use base::fact::FactValue;
use base::id::Uuid;
use contract::attributes::{DEVELOPER, SANDBOX_WALL};
use contract::refusal::Refusal;
use contract::state::{STATE, State};
use std::collections::BTreeMap;

/// Where a sandbox stands, as its STATE fact says it: the Sandbox kind's two states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SandboxStanding {
    /// Its developer is a member of the product.
    Joined,
    /// Its developer was removed from the product.
    Removed,
}

/// A Sandbox unit of a product: the unit, its developer, its wall and where it stands.
#[derive(Debug, Clone)]
pub struct SandboxHeld {
    pub(super) unit: Uuid,
    pub(super) developer: Uuid,
    pub(super) wall: Uuid,
    pub(super) standing: SandboxStanding,
}

impl SandboxHeld {
    /// The sandbox the unit `unit`, whose current facts are `facts`, is: none for a unit of the product that states no sandbox wall, its
    /// keeper or a key.
    ///
    /// # Errors
    /// `FactOutsideVersion` for a sandbox that states no developer, or a state the Sandbox kind does not name; as `Stated::id`.
    pub(super) fn of(unit: Uuid, facts: &BTreeMap<Uuid, FactValue>) -> Result<Option<Self>, Refusal> {
        let Some(wall) = Stated::of(facts, SANDBOX_WALL).id()? else { return Ok(None) };
        let developer = Stated::of(facts, DEVELOPER).id()?.ok_or(Refusal::FactOutsideVersion)?;
        let state = match Stated::of(facts, STATE) {
            Stated::Value(state) => state,
            Stated::Unstated => return Err(Refusal::FactOutsideVersion),
        };
        let standing = if *state == State::Active.value()? {
            SandboxStanding::Joined
        } else if *state == State::Removed.value()? {
            SandboxStanding::Removed
        } else {
            return Err(Refusal::FactOutsideVersion);
        };
        Ok(Some(Self { unit, developer, wall, standing }))
    }

    /// The sandbox wall `developer` is a member by, among the sandboxes `held` of a product: the latest, by the order of their units' ids,
    /// when the developer joined more than once; a removed sandbox is none.
    pub(super) fn latest_of(held: &[Self], developer: Uuid) -> Option<Uuid> {
        held.iter().rfind(|sandbox| sandbox.developer == developer && sandbox.standing == SandboxStanding::Joined).map(|sandbox| sandbox.wall)
    }

    /// The sandbox wall.
    pub(crate) const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The developer the sandbox is of.
    pub(crate) const fn developer(&self) -> Uuid {
        self.developer
    }
}
