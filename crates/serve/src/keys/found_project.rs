//! The founding of a product's project wall with its developer's two keys.

use super::keyed::Keyed;
use super::made::Made;
use crate::Front;
use crate::deploy::Target;
use crate::keeper::{Ground, Keeper, Under};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::secret;
use contract::wire::{self, Environment};
use serde_json::json;

impl Front {
    /// The project wall `project` of `product`, founded by the product's keeper with both of the developer's keys begun on it, and the
    /// secrets of the two. A second factor, `second`, is read first when one was sent, so a forged one founds nothing. The caller holds
    /// `carried`.
    ///
    /// A call that stopped before its answer is finished by this one on the same project wall: the keeper it stated is the one read
    /// here, and the keys it began, whose secrets nobody was shown, are ended before the two of this call are begun.
    ///
    /// # Errors
    /// `ProductIdHeld` when the product's keeper is of another project wall or another developer; the refusals of `ground`,
    /// `factor_read` and `raised`.
    pub(crate) async fn found_project(&self, product: Uuid, developer: Uuid, project: Uuid, second: wire::Second) -> Result<Keyed, Refusal> {
        let kept = self.keeper_of(product).await?;
        let ground = self.ground(project, Environment::Live, kept.as_ref()).await?;
        self.factor_read(second).await?;
        let keeper = match kept {
            Some(keeper) if keeper.project() == project && keeper.holder() == developer => keeper,
            Some(_another) => return Err(Refusal::ProductIdHeld),
            None => self.keeper_stated(Keeper::of(product, project, developer, secret::drawn()?)).await?,
        };
        match ground {
            Ground::Founded { .. } => self.unshown_ended(&keeper).await?,
            Ground::Issued => {}
        }
        let (sandbox, production) = (Made::drawn(Target::Sandbox)?, Made::drawn(Target::Production)?);
        self.keys_stated(product, &[(Target::Sandbox, sandbox.half.key), (Target::Production, production.half.key)]).await?;
        let founding = self.raised(project, ground, Under::Itself, &keeper, &[sandbox.half.clone(), production.half.clone()]).await?;
        // A publishable key per environment: drawn and shown here, begun on no wall and kept nowhere (`KeyKind`).
        let (open_sandbox, open_production) = (Made::drawn(Target::Sandbox)?, Made::drawn(Target::Production)?);
        let publishable = json!({"sandbox": open_sandbox.shown_publishable(project)?, "production": open_production.shown_publishable(project)?});
        let shown = json!({"sandbox": sandbox.shown(project)?, "production": production.shown(project)?, "publishable": publishable});
        Ok(Keyed { founding, shown })
    }
}
