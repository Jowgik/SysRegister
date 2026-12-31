//! The reopening of walls already founded.

use crate::refusal::Refusal;
use crate::walls::door::Walls;
use crate::walls::reopened::Reopened;
use crate::writer::{Clock, Writer};
use base::id::Uuid;
use std::collections::BTreeMap;
use transaction::Header;

impl Walls {
    /// Reopen a wall already founded (a restart, a replay on a second database, a second engine resuming) from a recorded
    /// transaction of it: the wall is the one its header holds, never an id a caller names.
    ///
    /// # Errors
    /// As `start`.
    pub async fn open(&self, by: &Header<crate::cause::Cause, base::mark::Read>, clock: Clock) -> Result<Writer, Refusal> {
        self.start(by.wall(), clock).await
    }

    /// Reopen every wall a founding act names (a restart), each with its one writer on `clock`: each wall with what came of its open,
    /// so a wall that cannot open (its key destroyed, a writer already open) leaves the others open. A wall whose founding act holds and
    /// which the record's own list lacks is put on it (`list_founded`).
    ///
    /// # Errors
    /// As `founded_walls`: the database library's refusal, or the action unit's refusal of a row it cannot read; as `list_founded`.
    pub async fn reopen_all(&self, clock: &Clock) -> Result<Vec<Reopened>, Refusal> {
        let mut reopened = Vec::new();
        for (wall, held) in self.listed().await? {
            let writer = match held {
                Ok(()) => self.start(wall, clock.clone()).await,
                Err(refused) => Err(refused),
            };
            reopened.push(Reopened { wall, writer });
        }
        Ok(reopened)
    }

    /// Every founded wall as `founded_walls` gives it, each whose founding act holds and which the record's own list lacks put on it
    /// first (`list_founded`): the one place the list is derived from the founding acts, at a restart and after the run that applies the
    /// row security step (`apply`).
    ///
    /// # Errors
    /// As `founded_walls`; as `list_founded`.
    pub(super) async fn listed(&self) -> Result<BTreeMap<Uuid, Result<(), Refusal>>, Refusal> {
        let listed = self.founded_here().await?;
        let founded = self.founded_walls().await?;
        for (wall, held) in &founded {
            if held.is_ok() && !listed.contains(wall) {
                self.list_founded(*wall).await?;
            }
        }
        Ok(founded)
    }
}
