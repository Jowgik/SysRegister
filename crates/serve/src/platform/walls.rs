//! The read of which walls a product has.

use super::product_walls::ProductWalls;
use super::sandbox_held::SandboxStanding;
use super::stated::Stated;
use crate::Front;
use base::fact::FactValue;
use base::id::Uuid;
use contract::attributes::{LIVE_WALL, PROJECT_WALL};
use contract::refusal::Refusal;
use std::collections::BTreeMap;

impl Front {
    /// Every wall of `product`, whose current facts are `facts`: its project wall and its live wall when it states them, and each sandbox
    /// wall the platform states for it, a removed member's apart.
    ///
    /// # Errors
    /// The refusals of reading the platform wall's facts.
    pub(super) async fn product_walls(&self, product: Uuid, facts: &BTreeMap<Uuid, FactValue>) -> Result<ProductWalls, Refusal> {
        let mut walls = ProductWalls { held: Vec::new(), removed: Vec::new() };
        for attribute in [PROJECT_WALL, LIVE_WALL] {
            if let Some(wall) = Stated::of(facts, attribute).id()? {
                walls.held.push(wall);
            }
        }
        for sandbox in self.sandboxes(product).await? {
            match sandbox.standing {
                SandboxStanding::Joined => walls.held.push(sandbox.wall),
                SandboxStanding::Removed => walls.removed.push(sandbox.wall),
            }
        }
        Ok(walls)
    }
}
