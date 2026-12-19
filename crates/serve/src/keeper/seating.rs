//! The finding of the keeper's seat on a wall.

use super::seat::Seat;
use super::whole::Keeper;
use crate::{Front, Opened};
use base::mark::Read as Marked;
use contract::place::KeyIds;
use contract::refusal::Refusal;
use engine::read::Read;
use store::stored::Cell;
use store::trigger::key::KeyColumn;
use trigger::key::{KeyRow, OriginKey};

impl Front {
    /// The keeper's row on the wall `opened`, when it founded the wall: read by its public half, by the store's own column.
    pub(super) async fn keeper_row(&self, opened: &Opened, keeper: &Keeper) -> Result<Option<KeyRow<Marked>>, Refusal> {
        let public = OriginKey::public_of(keeper.seed.as_slice())?;
        let rows: Vec<KeyRow<Marked>> = self.walls(&opened.environment).select(&opened.writer, &Read::<KeyRow<Marked>>::of()?.equals(KeyColumn::Public, Cell::Bytes(public.to_vec()))).await?;
        Ok(rows.into_iter().next())
    }

    /// The keeper's seat on the wall `opened`, when it founded the wall.
    pub(super) async fn seat(&self, opened: &Opened, keeper: &Keeper) -> Result<Option<Seat>, Refusal> {
        let row = self.keeper_row(opened, keeper).await?;
        Ok(row.map(|row| Seat { wall: opened.writer.wall(), ids: KeyIds::new(row.public().origin(), row.public().id(), row.public().agent()) }))
    }
}
