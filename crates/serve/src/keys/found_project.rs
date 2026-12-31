//! The founding of a product's project wall by its keeper.

use crate::Front;
use crate::keeper::{Ground, Keeper, Under};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::secret;
use contract::wire::{self, Environment};

impl Front {
    /// The project wall `project` of `product`, founded by the product's keeper with no key of the developer: its founding act's
    /// transaction. The developer makes each key by their own order (`Front::new_key`; founder, 2026-12-29: "don't provision key unless
    /// user provisions it"). A second factor, `second`, is read first when one was sent, so a forged one founds nothing. The caller holds
    /// `carried`.
    ///
    /// A call that stopped before its answer is finished by this one on the same project wall: the keeper it stated is the one read here.
    /// An engine released before 2026-12-29 began two keys in the founding; when that is the call that stopped, nobody was shown their
    /// secrets, so each is ended here.
    ///
    /// # Errors
    /// `ProductIdHeld` when the product's keeper is of another project wall or another developer; the refusals of `ground`,
    /// `factor_read`, `unshown_ended` and `raised`.
    pub(crate) async fn found_project(&self, product: Uuid, developer: Uuid, project: Uuid, second: wire::Second) -> Result<Uuid, Refusal> {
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
        Box::pin(self.raised(project, ground, Under::Itself, &keeper, &[])).await
    }
}
