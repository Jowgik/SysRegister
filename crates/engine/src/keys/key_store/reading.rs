//! Reads a wall's key from the key database.

use crate::keys::columns::{DestroyedColumn, WallKeyColumn};
use crate::keys::key_store::KeyStore;
use crate::refusal::Refusal;
use crate::store::Prepared;
use ::store::tag::WallKey;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use sea_query::Query;
use sqlx::Row;
use store::wall;
use zeroize::Zeroizing;

impl KeyStore {
    /// The secret of `wall`: from memory, or read from the database once and held.
    pub(super) async fn secret(&self, wall: Uuid) -> Result<Zeroizing<[u8; 32]>, Refusal> {
        if let Some(secret) = self.held.lock().await.get(&wall) {
            return Ok(Zeroizing::new(**secret));
        }
        let destroyed = Query::select().column(DestroyedColumn::Wall).from(DestroyedColumn::Table).and_where(wall::holds(wall, DestroyedColumn::Wall)).to_owned();
        if Prepared::select(&destroyed)?.bound().fetch_optional(&self.pool).await?.is_some() {
            return Err(Refusal::WallKeyUnavailable);
        }
        let kept = Query::select().column(WallKeyColumn::Secret).from(WallKeyColumn::Table).and_where(wall::holds(wall, WallKeyColumn::Wall)).to_owned();
        let row = Prepared::select(&kept)?.bound().fetch_optional(&self.pool).await?.ok_or(Refusal::WallKeyUnavailable)?;
        let bytes = Zeroizing::new(row.try_get::<Vec<u8>, usize>(0)?);
        let secret = Zeroizing::new(<[u8; 32]>::try_from(bytes.as_slice()).map_err(|_not_32| UnitRefusal::LeafNotThirtyTwoBytes)?);
        let _held = self.held.lock().await.insert(wall, Zeroizing::new(*secret));
        Ok(secret)
    }

    /// The key of `wall`: from memory, or read from the database once and held.
    pub(super) async fn kept(&self, wall: Uuid) -> Result<WallKey, Refusal> {
        Ok(WallKey::new(wall, *self.secret(wall).await?))
    }
}
