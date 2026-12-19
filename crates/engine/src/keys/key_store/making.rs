//! Makes a new wall's key in the key database.

use crate::keys::columns::WallKeyColumn;
use crate::keys::key_store::KeyStore;
use crate::refusal::Refusal;
use crate::store::Prepared;
use ::store::tag::WallKey;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{Expr, Query};
use store::stored::Cell;

impl KeyStore {
    /// A new wall's key, made from the operating system's random bits and written once.
    pub(super) async fn made(&self, wall: Uuid) -> Result<WallKey, Refusal> {
        let secret = Self::drawn()?;
        let mut insert = Query::insert();
        let _row = insert
            .into_table(WallKeyColumn::Table)
            .columns([WallKeyColumn::Wall, WallKeyColumn::Secret])
            .values([Expr::val(Cell::Id(wall).value()), Expr::val(Cell::Leaf(*secret).value())])
            .map_err(|_mismatch| UnitRefusal::StatementMismatch)?;
        let _sent = Prepared::insert(&insert)?.bound().execute(&self.pool).await?;
        let key = WallKey::new(wall, *secret);
        let _first = self.held.lock().await.insert(wall, secret);
        Ok(key)
    }
}
