//! The issuing of a wall to be founded.

use crate::refusal::Refusal;
use crate::walls::door::Walls;
use crate::walls::foundation::Foundation;
use crate::writer::Clock;
use base::id::{self, Uuid};

impl Walls {
    /// Issue a wall to be founded: the engine issues its id and has the key service make the wall's key. The caller reads the id
    /// from the foundation, signs the founding act's claim with it, and hands both to `found`.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the key service cannot make the wall's key.
    pub async fn foundation(&self, clock: Clock) -> Result<Foundation, Refusal> {
        let wall = id::issue();
        let _key = self.keys.found(wall).await?;
        Ok(Foundation { wall, clock })
    }

    /// Take up again a wall the engine issued and did not found before it stopped: the key service holds the wall's key, which only
    /// `foundation` makes, so no id a caller chose is taken. A wall that was founded is refused by its founding act's own gate
    /// (`FoundingOnUsedWall`), or by `start` while its writer is open.
    ///
    /// # Errors
    /// `WallKeyUnavailable` when the key service holds no key for the wall.
    pub async fn issued(&self, wall: Uuid, clock: Clock) -> Result<Foundation, Refusal> {
        let _key = self.keys.wall_key(wall).await?;
        Ok(Foundation { wall, clock })
    }
}
