//! A signed command applied to its wall.

use crate::admission::admitted;
use crate::front::Front;
use crate::{limit, platform};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::{self, Environment};
use engine::outcome::Outcome;

impl Front {
    /// The signed command applied by the writer of `wall`, which proves it against the wall's keys: the one path of every act, the
    /// acts route's and a deploy's alike. A front started with a cap reads its database's size here (the engine's fifth fixed
    /// statement) and refuses the write when the database is at or over it; a front started without one reads nothing. A write to a wall
    /// of a product closing or closed is refused `ProductNotActive` (ADR 0011), read from the front's standings under the read side of
    /// `carried`, held across the apply: a product's closing, which holds the write side, comes wholly before or wholly after it.
    ///
    /// # Errors
    /// `ProductNotActive`; the refusals of the cap, the claim's window, the second factor and the writer.
    pub(crate) async fn apply(&self, wall: Uuid, act: wire::Act) -> Result<Outcome, Refusal> {
        let opened = self.opened(wall).await?;
        self.room().await?;
        let (command, factor) = act.into_parts();
        let received = command.signed()?;
        admitted(received.claim(), wall)?;
        if opened.environment == Environment::Live && wall != self.platform.wall() {
            match platform::KeyAct::of(received.claim().action())? {
                platform::KeyAct::Keys => self.factor_read(factor).await?,
                platform::KeyAct::Other => {}
            }
        }
        let outcome = {
            let standings = self.carried.read().await;
            platform::admit(&standings, wall)?;
            opened.writer.apply(command).await?
        };
        if matches!(&outcome, Outcome::Applied(_)) {
            self.count_write(wall, &opened.environment).await;
        }
        Ok(outcome)
    }

    /// Whether the product's databases have room for a write: a front started with a cap reads their size and holds it to the cap; a front
    /// started without one reads nothing.
    ///
    /// # Errors
    /// `StorageOverLimit` at or over the cap; the engine's refusal of the measure.
    pub(crate) async fn room(&self) -> Result<(), Refusal> {
        if self.limit.is_none() {
            return Ok(());
        }
        let sandbox_bytes = self.sandbox.measure().await?;
        let live_bytes = self.live.measure().await?;
        let Some(bytes) = sandbox_bytes.checked_add(live_bytes) else {
            return Err(Refusal::StorageOverLimit);
        };
        limit::admit(self.limit, bytes)
    }
}
