//! The wall a key signs on in its environment.

use super::home::Home;
use crate::Front;
use crate::deploy::Target;
use crate::platform::ProductKeys;
use base::id::Uuid;
use contract::refusal::Refusal;
use trigger::key::{HeldKey, KeySet};

impl Front {
    /// The wall `key`, the developer's key of `target` on `product`, signs on in its environment. The live wall holds the Production
    /// keys; for a Sandbox key it is the sandbox wall that holds it, each developer's sandbox holding its own keys. None until that wall
    /// is founded, or when the wall was founded by a key of the developer's own signing, which `key` was never begun on.
    ///
    /// # Errors
    /// The refusals of reading the platform wall's facts or the environment walls' key rows.
    pub(super) async fn environment_home(&self, product: Uuid, keys: &ProductKeys, target: Target, key: &HeldKey) -> Result<Option<Home>, Refusal> {
        match target {
            Target::Production => {
                let Some(wall) = keys.live else { return Ok(None) };
                Self::home_holding(&self.wall_keys(&self.opened(wall).await?).await?, key)
            }
            Target::Sandbox => {
                for wall in self.sandbox_walls(product).await? {
                    if let Some(home) = Self::home_holding(&self.wall_keys(&self.opened(wall).await?).await?, key)? {
                        return Ok(Some(home));
                    }
                }
                Ok(None)
            }
        }
    }

    /// The place of `key` on the wall whose keys are `held`, when they hold it; `None` when they hold it not.
    fn home_holding(held: &KeySet, key: &HeldKey) -> Result<Option<Home>, Refusal> {
        match held.named(key.id()) {
            Ok(own) => Ok(Some(Home { wall: held.wall(), agent: own.agent() })),
            Err(trigger::refusal::Refusal::KeyUnknown) => Ok(None),
            Err(other) => Err(Refusal::Trigger(other)),
        }
    }
}

#[cfg(test)]
#[path = "../../tests/doors/key.rs"]
mod doors;
