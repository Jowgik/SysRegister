//! The founding of a developer's sandbox wall on a product.

use super::made::Made;
use crate::Front;
use crate::deploy::Target;
use crate::keeper::{Ground, Under};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::Environment;
use serde_json::Value;
use trigger::key::KeyMeta;

impl Front {
    /// The sandbox wall `wall` of `developer` on `product`, founded by the product's keeper under its project. The developer who holds
    /// the product's keys has the standing Sandbox keys begun on it; a developer joining another developer's product has a Sandbox key
    /// drawn for them, begun on the project wall so its place is read there, and begun on the sandbox wall it signs on, its secret in
    /// the reply. A wall the keeper founded already is taken as it stands and draws no second key, so a join sent again answers once.
    /// A call stopped after the wall was founded and before the holder's keys were begun is finished by the same call: the holder's
    /// standing keys are passed whenever it holds them, and `raised` begins the ones the stopped call left, skipping those already held.
    ///
    /// # Errors
    /// `ProductKeysUnheld` when the front made no keys of the product; the refusals of `ground`, `raised`, `begun` and `keys_stated`.
    pub(crate) async fn found_sandbox(&self, product: Uuid, developer: Uuid, wall: Uuid) -> Result<FoundedSandbox, Refusal> {
        let keeper = self.keeper_of(product).await?.ok_or(Refusal::ProductKeysUnheld)?;
        let ground = self.ground(wall, Environment::Sandbox, Some(&keeper)).await?;
        let (halves, made) = if keeper.holder() == developer {
            (self.standing_halves(&keeper, Target::Sandbox).await?, None)
        } else {
            match ground {
                Ground::Founded { .. } => (Vec::new(), None),
                Ground::Issued => {
                    let made = Made::drawn(&Target::Sandbox, KeyMeta::new(developer, "sandbox key", "joins a product's sandbox wall", "person", "read-write")?)?;
                    self.keys_stated(product, &[(Target::Sandbox, made.half().key())]).await?;
                    self.begun(&self.opened(keeper.project()).await?, &keeper, &[made.half()]).await?;
                    (vec![made.half()], Some(made))
                }
            }
        };
        let founding = Box::pin(self.raised(wall, ground, Under::Project(keeper.project()), &keeper, &halves)).await?;
        let key = match made {
            Some(made) => Some(made.shown(keeper.project())?),
            None => None,
        };
        Ok(FoundedSandbox { founding, key })
    }
}

/// A developer's sandbox wall founded (`Front::found_sandbox`).
#[derive(Debug)]
pub struct FoundedSandbox {
    /// Its founding act's transaction.
    pub(crate) founding: Uuid,
    /// The Sandbox key drawn for a developer who joins, as the reply shows it.
    pub(crate) key: Option<Value>,
}
