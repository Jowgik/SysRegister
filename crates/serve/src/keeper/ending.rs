//! The end of one developer's key on a wall.

use super::stands::stands;
use super::whole::Keeper;
use crate::{Front, Opened};
use base::id::Uuid;
use contract::refusal::Refusal;

impl Front {
    /// The developer's key `key` ended by `keeper` on the wall `opened`, when it stands there.
    pub(super) async fn ended(&self, opened: &Opened, keeper: &Keeper, key: Uuid) -> Result<(), Refusal> {
        let Some(seat) = self.seat(opened, keeper).await? else { return Ok(()) };
        let held = self.wall_keys(opened).await?;
        if held.holds(key) && stands(held.named(key)?) {
            let _ended = Refusal::applied(&opened.writer.apply(keeper.ends(seat, "ends the developer's key", &[key])?).await?)?;
        }
        Ok(())
    }
}
