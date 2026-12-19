//! Reads the wrapped data keys the key database holds.

use crate::keys::columns::ValueKeyColumn;
use crate::keys::identity::ValueId;
use crate::keys::key_store::KeyStore;
use crate::keys::wrap_key::WrapKey;
use crate::refusal::Refusal;
use crate::store::Prepared;
use base::id::Uuid;
use sea_query::{Expr, ExprTrait, Query};
use sqlx::Row;
use store::stored::Cell;
use store::wall;

impl KeyStore {
    /// The wrapped key the database holds for `value`, if any.
    ///
    /// # Errors
    /// The database's refusal.
    pub(super) async fn written_key(&self, value: &ValueId) -> Result<Option<Vec<u8>>, Refusal> {
        let select = Query::select()
            .column(ValueKeyColumn::Wrapped)
            .from(ValueKeyColumn::Table)
            .and_where(wall::holds(value.wall(), ValueKeyColumn::Wall))
            .and_where(Expr::col(ValueKeyColumn::Value).eq(Expr::val(Cell::Bytes(value.encode()).value())))
            .to_owned();
        Prepared::select(&select)?.bound().fetch_optional(&self.pool).await?.map(|row| row.try_get::<Vec<u8>, usize>(0)).transpose().map_err(Into::into)
    }

    /// Load the value keys the database holds for `wall` into `wrap`'s map, once for the service. A seal then reads the key it
    /// stored and never draws another for the same value.
    ///
    /// # Errors
    /// The database's refusal; `WallKeyUnavailable` when the memory is poisoned; `ValueSealFailed` for a wrapped key that does not open.
    pub(super) async fn load(&self, wall: Uuid, wrap: &WrapKey) -> Result<(), Refusal> {
        let mut loaded = self.loaded.lock().await;
        if loaded.contains(&wall) {
            return Ok(());
        }
        let select = Query::select()
            .columns([ValueKeyColumn::Value, ValueKeyColumn::Wrapped])
            .from(ValueKeyColumn::Table)
            .and_where(wall::holds(wall, ValueKeyColumn::Wall))
            .to_owned();
        let rows = Prepared::select(&select)?.bound().fetch_all(&self.pool).await?;
        let mut held = self.values.lock().map_err(|_poisoned| Refusal::WallKeyUnavailable)?;
        for row in rows {
            let value = ValueId::decode(row.try_get::<Vec<u8>, usize>(0)?.as_slice())?;
            let wrapped = row.try_get::<Vec<u8>, usize>(1)?;
            let data = wrap.unwrapped(&value, &wrapped)?;
            let _kept = held.keys.insert(value, data);
        }
        let _new = loaded.insert(wall);
        Ok(())
    }
}
