//! The count of a wall's rows.

use crate::read::Read;
use crate::refusal::Refusal;
use crate::store::{Prepared, Walled};
use crate::walls::door::Walls;
use crate::writer::Writer;
use sqlx::Row;
use store::stored::Stored;

impl Walls {
    /// How many rows of the table of `S` meet `read`, in the wall `by` serves: the engine builds the statement and adds the
    /// wall's predicate.
    ///
    /// # Errors
    /// The database library's refusal.
    pub async fn count<S: Stored>(&self, by: &Writer, read: &Read<S>) -> Result<i64, Refusal> {
        let select = Prepared::select(&read.counted())?.of_wall::<S>(by.wall())?;
        let mut transaction = Walled::snapshot(&self.pool, by.wall()).await?;
        let row = select.bound().fetch_one(transaction.connection()).await;
        Ok(transaction.ended(row.map_err(Refusal::from)).await?.try_get::<i64, usize>(0)?)
    }
}
