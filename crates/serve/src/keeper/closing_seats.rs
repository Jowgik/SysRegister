//! The gathering of a product's walls before its delete.

use super::closing::Closing;
use super::whole::Keeper;
use crate::Front;
use base::id::Uuid;
use contract::refusal::Refusal;

impl Front {
    /// The walls `walls` of a product, each with the keeper's seat on it, read before any act of its delete.
    ///
    /// # Errors
    /// `ProductWallOwnKeyed` when the product has a wall and no keeper, or a wall its keeper did not found: the developer's own key founded
    /// it, which the front does not hold; the refusals of opening and reading each wall.
    pub(crate) async fn closing(&self, keeper: Option<Keeper>, walls: &[Uuid]) -> Result<Closing, Refusal> {
        if walls.is_empty() {
            return Ok(Closing::Wallless);
        }
        let keeper = keeper.ok_or(Refusal::ProductWallOwnKeyed)?;
        let mut seats = Vec::new();
        for wall in walls {
            let opened = self.opened(*wall).await?;
            let seat = self.seat(&opened, &keeper).await?.ok_or(Refusal::ProductWallOwnKeyed)?;
            seats.push((opened, seat));
        }
        Ok(Closing::Seated { keeper, seats })
    }
}
