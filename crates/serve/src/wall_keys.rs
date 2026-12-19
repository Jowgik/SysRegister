//! The keys of an open wall, read from its rows.

use crate::front::Front;
use crate::opened::Opened;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::read::Read;
use trigger::key::{KeyEndRow, KeyRow};

impl Front {
    /// The keys of the wall `opened`, as its rows hold them: every key begun, each ended by its end row.
    pub(crate) async fn wall_keys(&self, opened: &Opened) -> Result<trigger::key::KeySet, Refusal> {
        Ok(self.wall_key_ids(opened).await?.0)
    }

    /// The keys of the wall `opened`, as `wall_keys` reads them, and the id of every key begun there, in the order of its rows.
    pub(crate) async fn wall_key_ids(&self, opened: &Opened) -> Result<(trigger::key::KeySet, Vec<Uuid>), Refusal> {
        let walls = self.walls(&opened.environment);
        let rows: Vec<KeyRow<Marked>> = walls.select(&opened.writer, &Read::<KeyRow<Marked>>::of()?).await?;
        let ends: Vec<KeyEndRow<Marked>> = walls.select(&opened.writer, &Read::<KeyEndRow<Marked>>::of()?).await?;
        let begun = rows.iter().map(|row| row.public().id()).collect();
        Ok((trigger::key::KeySet::of(opened.writer.wall(), &rows, &ends)?, begun))
    }
}
