//! The keeper's new key on the walls of a product restored after its delete (ADR 0017:31; founder, 2026-12-21: "then C").

use super::administrator::Administrator;
use super::stands::stands;
use super::whole::Keeper;
use crate::{Front, Opened};
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::read::Read;
use trigger::key::{KeyNamed, KeyRow};

/// What the wall holds of a keeper: its key standing, its key ended, or no key of it.
#[derive(Debug, Clone,PartialEq, Eq)]
pub enum Kept {
    /// The keeper's key stands on the wall.
    Standing,
    /// The keeper's key was begun on the wall and ended.
    Ended,
    /// No key of the keeper was begun on the wall.
    Unbegun,
}

impl Front {
    /// What the wall `opened` holds of `keeper`'s key.
    ///
    /// # Errors
    /// The refusals of reading the wall's keys.
    pub(crate) async fn kept(&self, opened: &Opened, keeper: &Keeper) -> Result<Kept, Refusal> {
        let Some(seat) = self.seat(opened, keeper).await? else { return Ok(Kept::Unbegun) };
        let held = self.wall_keys(opened).await?;
        if stands(held.named(seat.ids.named(&KeyNamed::Id))?) { Ok(Kept::Standing) } else { Ok(Kept::Ended) }
    }

    /// The keeper `keeper`'s key begun on the wall `opened` by its platform administration agent `administrator`, when no key of the
    /// keeper is begun there: the one act the administration's key signs at a restore after a delete, which the wall admits only while no
    /// other agent's key stands (`Applying::administered`). It signs as the wall's first agent, the agent of the wall's founding key, the
    /// earliest key row of another agent than the administration's. A wall that holds the keeper's key is left as it is.
    ///
    /// # Errors
    /// `AdministrationMissing` when the wall holds no key of the administration agent; `PlatformKeyMissing` when it holds no key of
    /// another agent; the refusals of the reads and of the act.
    pub(crate) async fn keeper_begun(&self, opened: &Opened, keeper: &Keeper, administrator: &Administrator, ordered: &str) -> Result<(), Refusal> {
        match self.kept(opened, keeper).await? {
            Kept::Standing => return Ok(()),
            Kept::Ended | Kept::Unbegun => {}
        }
        let seat = self.administrator_seat(opened, administrator).await?.ok_or(Refusal::AdministrationMissing)?;
        let rows: Vec<KeyRow<Marked>> = self.walls(&opened.environment).select(&opened.writer, &Read::<KeyRow<Marked>>::of()?).await?;
        let first = rows.iter().filter(|row| row.public().agent() != administrator.agent()).min_by_key(|row| row.start()).map(|row| row.public().agent()).ok_or(Refusal::PlatformKeyMissing)?;
        let command = administrator.begins_keeper(&seat, keeper, first, ordered)?;
        let _begun = Refusal::applied(&opened.writer.apply(command).await?)?;
        Ok(())
    }
}
