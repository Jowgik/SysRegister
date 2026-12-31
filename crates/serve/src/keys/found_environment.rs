//! The founding of an environment's wall under a product's project.

use crate::Front;
use crate::deploy::Target;
use crate::keeper::Under;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire;

impl Front {
    /// The wall `wall` of `target`'s environment, founded by the product's keeper under the product's project, with each key of
    /// `developer` that stands for the environment begun on it. The Production key's wall reads the portal's second factor, `second`, when
    /// one was sent. A call that stopped is finished by the same call. The caller holds `carried`.
    ///
    /// # Errors
    /// `ProductKeysUnheld`; the refusals of `ground`, `factor_read` and `raised`.
    pub(crate) async fn found_environment(&self, product: Uuid, developer: Uuid, wall: Uuid, target: Target, second: wire::Second) -> Result<Uuid, Refusal> {
        let keeper = self.keeper_of(product).await?.ok_or(Refusal::ProductKeysUnheld)?;
        if keeper.holder() != developer {
            return Err(Refusal::ProductKeysUnheld);
        }
        let ground = self.ground(wall, target.environment(), Some(&keeper)).await?;
        match target {
            Target::Production => self.factor_read(second).await?,
            Target::Sandbox => {}
        }
        let halves = self.standing_halves(&keeper, target).await?;
        Box::pin(self.raised(wall, ground, Under::Project(keeper.project()), &keeper, &halves)).await
    }
}
