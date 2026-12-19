//! Inserting rows in a transaction.

use super::prepared::Prepared;
use super::work::Work;
use crate::refusal::Refusal;

impl Work {
    /// Insert one row, built by its unit, with its tag under the wall's key.
    ///
    /// # Errors
    /// The database library's refusal, typed: a key, a reference or a check the table holds.
    pub(crate) async fn insert(&mut self, insert: Prepared) -> Result<(), Refusal> {
        let params = insert.tagged(&self.key)?;
        let _done = Prepared::binding(&insert.sql, params.into_iter()).execute(self.transaction.connection()).await?;
        Ok(())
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
