//! The read of a wall's keys with no writer.

use crate::read::Read;
use crate::refusal::Refusal;
use crate::store::{Prepared, Walled, Work};
use crate::walls::door::Walls;
use base::id::Uuid;
use sqlx::postgres::PgRow;
use trigger::key::{KeyEndRow, KeyRow, KeySet};

impl Walls {
    /// The keys `wall` holds in its records, as its key rows and end rows state them: the one read of a wall's keys that needs no
    /// writer, for a request whose proof is decided before the wall is opened (the host's gate, `control::prove`). The rows are
    /// read under the wall's own key from the key service, as every row is, and held to its wall.
    ///
    /// # Errors
    /// The database library's refusal; `RowTagFailed` when a row's tag is not its row's; `WallKeyUnavailable` when the service
    /// holds no key of the wall; the key set's refusals (`KeyIdAmbiguous`, `KeyUnknown`, `KeyEndsBeforeStart`).
    pub async fn key_set(&self, wall: Uuid) -> Result<KeySet, Refusal> {
        let mut transaction = Walled::snapshot(&self.pool, wall).await?;
        let read = Self::key_rows(&mut transaction).await;
        let (rows, ends) = transaction.ended(read).await?;
        let rows: Vec<KeyRow<base::mark::Read>> = Work::read_all(rows, self.keys.as_ref()).await?;
        let ends: Vec<KeyEndRow<base::mark::Read>> = Work::read_all(ends, self.keys.as_ref()).await?;
        Ok(KeySet::of(wall, &rows, &ends)?)
    }

    /// The key rows and the end rows of the wall `transaction` serves, both read from its one snapshot, so a key is never read without
    /// an end committed beside it. No key of the service is asked for, so a wall it holds no key of, with no rows here, has none.
    async fn key_rows(transaction: &mut Walled<'static>) -> Result<(Vec<PgRow>, Vec<PgRow>), Refusal> {
        let wall = transaction.wall();
        let begun = Prepared::select(&Read::<KeyRow<base::mark::Read>>::of()?.rows())?.of_wall::<KeyRow<base::mark::Read>>(wall)?;
        let ended = Prepared::select(&Read::<KeyEndRow<base::mark::Read>>::of()?.rows())?.of_wall::<KeyEndRow<base::mark::Read>>(wall)?;
        let rows = transaction.rows(&begun.with_tag_of::<KeyRow<base::mark::Read>>()?).await?;
        Ok((rows, transaction.rows(&ended.with_tag_of::<KeyEndRow<base::mark::Read>>()?).await?))
    }
}
