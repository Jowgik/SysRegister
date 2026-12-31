//! Inserting rows in a transaction.

use super::prepared::Prepared;
use super::work::Work;
use super::written::counted;
use crate::refusal::Refusal;

impl Work {
    /// Insert the rows of one statement, built by their unit, each with its tag under the wall's key: one tag slot for each row
    /// (`store::stored::Insert::slots`), so the slots are the count of the rows the database must answer it wrote.
    ///
    /// # Errors
    /// `RowNotFound` when the database answers that it wrote another number of rows; the database library's refusal, typed: a key, a
    /// reference or a check the table holds.
    pub(crate) async fn insert(&mut self, insert: Prepared) -> Result<(), Refusal> {
        let params = insert.tagged(&self.key)?;
        let rows = u64::try_from(insert.slots.len()).map_err(|_beyond| Refusal::StatementTooWide)?;
        counted(&Prepared::binding(&insert.sql, params.into_iter()).execute(self.transaction.connection()).await?, rows)
    }

    /// Insert every row of a write set its unit listed (`Prepared::all`), in its order.
    ///
    /// # Errors
    /// As `insert`, for the first row refused.
    pub(crate) async fn insert_all(&mut self, rows: Vec<Prepared>) -> Result<(), Refusal> {
        for row in rows {
            self.insert(row).await?;
        }
        Ok(())
    }
}
