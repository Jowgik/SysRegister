//! The reading of how a wall stands for a keeper.

use super::ground::Ground;
use super::whole::Keeper;
use crate::Front;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::Environment;

impl Front {
    /// How the wall `wall` stands for `keeper`: issued in `environment` and not founded, or founded by this keeper.
    ///
    /// # Errors
    /// `WallUnknown` for a wall that was never issued or that another founded; `WallOfAnotherEnvironment`; the engine's refusal of a wall
    /// that did not open.
    pub(crate) async fn ground(&self, wall: Uuid, environment: Environment, keeper: Option<&Keeper>) -> Result<Ground, Refusal> {
        match self.opened(wall).await {
            Err(Refusal::WallUnknown) => {
                self.issued_in(wall, environment).await?;
                Ok(Ground::Issued)
            }
            Err(other) => Err(other),
            Ok(opened) => {
                let keeper = keeper.ok_or(Refusal::WallUnknown)?;
                let row = self.keeper_row(&opened, keeper).await?.ok_or(Refusal::WallUnknown)?;
                Ok(Ground::Founded { founding: row.tx() })
            }
        }
    }
}
