//! Destroys a wall's key in the key database.

use crate::keys::columns::DestroyedColumn;
use crate::keys::key_store::KeyStore;
use crate::refusal::Refusal;
use crate::store::Prepared;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{Expr, Query};
use store::stored::Cell;

impl KeyStore {
    /// Destroy the key of `wall`: a row of the destroyed keys table, and the key no longer held in memory. From then on the
    /// wall cannot be written and its rows cannot be read for use (`WallKeyUnavailable`).
    ///
    /// # Errors
    /// `UniqueViolation` for a key destroyed already; `ForeignKeyViolation` for a wall the service holds no key of; `RowNotFound`
    /// when the database answers that it wrote no row, the key then still held; the database library's refusal, typed.
    pub async fn destroy(&self, wall: Uuid) -> Result<(), Refusal> {
        let mut insert = Query::insert();
        let _row = insert
            .into_table(DestroyedColumn::Table)
            .columns([DestroyedColumn::Wall])
            .values([Expr::val(Cell::Id(wall).value())])
            .map_err(|_mismatch| UnitRefusal::StatementMismatch)?;
        Prepared::insert(&insert)?.one_written(&self.pool).await?;
        let _gone = self.held.lock().await.remove(&wall);
        Ok(())
    }
}
