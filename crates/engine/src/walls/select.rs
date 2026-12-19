//! The select of a wall's rows.

use crate::read::Read;
use crate::refusal::Refusal;
use crate::store::{Prepared, Selected, Walled, Work};
use crate::walls::door::Walls;
use crate::writer::Writer;
use base::id::Uuid;
use sqlx::postgres::PgRow;
use store::stored::Reads;

impl Walls {
    /// Select the rows of `read` in the table of `S`, in a transaction of their own, each read back as the unit's own type after its
    /// tag is checked under its wall's key (design.md E4). The engine builds the statement from the unit's table and `read`'s
    /// conditions and adds the predicate of the wall `by` serves, so no call reads another wall's rows (core-rules.md, bars 6
    /// and 8, design.md E6).
    ///
    /// # Errors
    /// The database library's refusal, or the unit's refusal of a row it cannot read; `RowTagFailed` when a row's tag is not
    /// its row's; `WallKeyUnavailable` when the service holds no key for a row's wall.
    pub async fn select<S: Reads>(&self, by: &Writer, read: &Read<S>) -> Result<Vec<S>, Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        self.select_open::<S>(by.wall(), Prepared::select(&read.rows())?.of_wall::<S>(by.wall())?).await
    }

    /// The statement as it is, read in a database transaction held to `wall`: only the engine's own reads, which build their own
    /// predicate, send it.
    pub(crate) async fn select_open<S: Reads>(&self, wall: Uuid, select: Selected) -> Result<Vec<S>, Refusal>
    where
        Refusal: From<S::Refusal>,
    {
        Work::read_all(self.rows_open::<S>(wall, &select).await?, self.keys.as_ref()).await
    }

    /// The rows of `S` the statement reads, each with its wall and its tag, in a database transaction held to `wall` and rolled back.
    /// No key is asked for, so a wall whose key the service does not hold still answers with the rows it has, or none.
    pub(super) async fn rows_open<S: Reads>(&self, wall: Uuid, select: &Selected) -> Result<Vec<PgRow>, Refusal> {
        let select = select.with_tag_of::<S>()?;
        let mut transaction = Walled::snapshot(&self.pool, wall).await?;
        let rows = transaction.rows(&select).await;
        transaction.ended(rows).await
    }
}
