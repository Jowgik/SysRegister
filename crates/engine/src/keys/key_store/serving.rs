//! Serves the engine as its key service from the key database.

use crate::keys::columns::ValueKeyColumn;
use crate::keys::identity::ValueId;
use crate::keys::identity::owner::Owner;
use crate::keys::key_store::KeyStore;
use crate::keys::opened::Opened;
use crate::keys::service::KeyService;
use crate::keys::wrap_key::WrapKey;
use crate::refusal::Refusal;
use crate::store::Prepared;
use ::store::tag::WallKey;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{Expr, ExprTrait, Query};
use sqlx::Row;
use std::collections::BTreeSet;
use std::future::Future;
use std::pin::Pin;
use store::stored::Cell;
use store::wall;

impl KeyService for KeyStore {
    fn found(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<WallKey, Refusal>> + Send + '_>> {
        Box::pin(self.made(wall))
    }

    fn wall_key(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<WallKey, Refusal>> + Send + '_>> {
        Box::pin(self.kept(wall))
    }

    fn issued(&self) -> Pin<Box<dyn Future<Output = Result<BTreeSet<Uuid>, Refusal>> + Send + '_>> {
        Box::pin(self.walls())
    }

    fn wrap_key(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<WrapKey, Refusal>> + Send + '_>> {
        Box::pin(async move {
            let wrap = self.wrapper(wall).await?;
            self.load(wall, &wrap).await?;
            Ok(wrap)
        })
    }

    fn persist<'a>(&'a self, wrap: &'a WrapKey) -> Pin<Box<dyn Future<Output = Result<(), Refusal>> + Send + 'a>> {
        Box::pin(async move {
            let pending = wrap.pending()?;
            for (value, wrapped) in &pending {
                let mut insert = Query::insert();
                let _row = insert
                    .into_table(ValueKeyColumn::Table)
                    .columns([ValueKeyColumn::Wall, ValueKeyColumn::Value, ValueKeyColumn::Wrapped])
                    .values([Expr::val(Cell::Id(value.wall()).value()), Expr::val(Cell::Bytes(value.encode()).value()), Expr::val(Cell::Bytes(wrapped.clone()).value())])
                    .map_err(|_mismatch| UnitRefusal::StatementMismatch)?;
                match Prepared::insert(&insert)?.one_written(&self.pool).await {
                    Ok(()) => {}
                    // A key this service drew on an earlier attempt is already written; the row is the same. Another writer's
                    // key is not: two writers sealed one value, and this batch cannot open its own bytes.
                    Err(Refusal::UniqueViolation(_used)) => {
                        if self.written_key(value).await?.as_deref() != Some(wrapped.as_slice()) {
                            return Err(Refusal::ValueKeyConflict);
                        }
                    }
                    Err(other) => return Err(other),
                }
            }
            let ids: Vec<ValueId> = pending.iter().map(|(value, _wrapped)| value.clone()).collect();
            wrap.persisted(&ids)
        })
    }

    fn erase(&self, wall: Uuid, value: ValueId) -> Pin<Box<dyn Future<Output = Result<(), Refusal>> + Send + '_>> {
        Box::pin(async move {
            let _wrap = self.wrapper(wall).await?;
            let mut delete = Query::delete();
            let _from = delete.from_table(ValueKeyColumn::Table);
            let _held = delete.and_where(wall::holds(wall, ValueKeyColumn::Wall));
            let _named = delete.and_where(Expr::col(ValueKeyColumn::Value).eq(Expr::val(Cell::Bytes(value.encode()).value())));
            // The count is not checked: no row is the answer to a destruction repeated from the record (`KeyService::erase`).
            let _deleted = Prepared::delete(&delete)?.bound().execute(&self.pool).await?;
            let mut held = self.values.lock().map_err(|_poisoned| Refusal::WallKeyUnavailable)?;
            let _gone = held.keys.remove(&value);
            let _pending = held.pending.remove(&value);
            Ok(())
        })
    }

    fn owned(&self, wall: Uuid, holder: Uuid, attribute: Uuid) -> Pin<Box<dyn Future<Output = Result<Vec<ValueId>, Refusal>> + Send + '_>> {
        Box::pin(self.owned_values(wall, holder, attribute))
    }

    fn standing(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<BTreeSet<Owner>, Refusal>> + Send + '_>> {
        Box::pin(self.owners(wall))
    }

    fn open_value(&self, wall: Uuid, value: ValueId, blob: Vec<u8>) -> Pin<Box<dyn Future<Output = Result<Opened, Refusal>> + Send + '_>> {
        Box::pin(async move {
            let wrap = self.wrapper(wall).await?;
            let data = if let Some(data) = wrap.cached(&value)? {
                data
            } else {
                let select = Query::select()
                    .column(ValueKeyColumn::Wrapped)
                    .from(ValueKeyColumn::Table)
                    .and_where(wall::holds(wall, ValueKeyColumn::Wall))
                    .and_where(Expr::col(ValueKeyColumn::Value).eq(Expr::val(Cell::Bytes(value.encode()).value())))
                    .to_owned();
                let Some(row) = Prepared::select(&select)?.bound().fetch_optional(&self.pool).await? else {
                    return Err(Refusal::ValueErased);
                };
                let wrapped = row.try_get::<Vec<u8>, usize>(0)?;
                let data = wrap.unwrapped(&value, &wrapped)?;
                wrap.remember(&value, &data)?;
                data
            };
            let plain = wrap.open_with(&value, blob.as_slice(), &data)?;
            Ok(Opened::of(value, plain))
        })
    }
}
