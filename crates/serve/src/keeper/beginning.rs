//! The beginning of a developer's keys on a wall.

use super::whole::Keeper;
use crate::keys::Half;
use crate::{Front, Opened};
use contract::refusal::Refusal;

impl Front {
    /// Each of `halves` begun by `keeper` on the wall `opened` that does not hold it. A wall the developer founded with a key of their own
    /// holds no keeper, and no key is begun on it.
    pub(crate) async fn begun(&self, opened: &Opened, keeper: &Keeper, halves: &[Half]) -> Result<(), Refusal> {
        let Some(seat) = self.seat(opened, keeper).await? else { return Ok(()) };
        let held = self.wall_keys(opened).await?;
        for half in halves {
            if !held.holds(half.key()) {
                let _begun = Refusal::applied(&opened.writer.apply(keeper.begins(seat.clone(), half.clone())?).await?)?;
            }
        }
        Ok(())
    }
}
