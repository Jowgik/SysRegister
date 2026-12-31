//! The founding of a wall by the keeper.

use super::ground::Ground;
use super::seat::Seat;
use super::under::Under;
use super::whole::Keeper;
use crate::Front;
use crate::keys::Half;
use base::id::{self, Uuid};
use contract::founding::Founder;
use contract::place::KeyIds;
use contract::refusal::Refusal;
use contract::wire;

impl Front {
    /// The wall `wall`, founded by `keeper` when `ground` says it is not yet, with each of `halves` begun on it that it does not hold: its
    /// founding act's transaction. Called again, it begins what is missing and nothing twice.
    ///
    /// # Errors
    /// The refusals of the founding and of each act; the project's declaring act unread.
    pub(crate) async fn raised(&self, wall: Uuid, ground: Ground, under: Under, keeper: &Keeper, halves: &[Half]) -> Result<Uuid, Refusal> {
        let founding = match ground {
            Ground::Founded { founding } => founding,
            Ground::Issued => {
                let founder = match under {
                    Under::Itself => Founder::of(wall)?,
                    Under::Project(project) => Founder::under(wall, project, self.declaring_of(project).await?)?,
                };
                let seat = Seat { wall, ids: KeyIds::new(id::issue(), id::issue(), founder.agent()) };
                let act = keeper.founds(&seat, founder)?;
                Refusal::applied(&self.founded(wall, wire::Founding::made(act.command, act.first)).await?.outcome)?
            }
        };
        let opened = self.opened(wall).await?;
        self.begun(&opened, keeper, halves).await?;
        // Every wall the keeper founds starts its platform administration agent in the same call, while the keeper's key stands
        // (ADR 0017; founder, 2026-12-21: "then C"); a wall founded before it starts it when the front starts (`administrations_started`).
        let administrator = self.administrator_held(keeper, &opened).await?;
        let _seat = self.administered(&opened, keeper, &administrator).await?;
        Ok(founding)
    }
}
