//! Reads a column of wall ids.

use super::prepared::Prepared;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{IntoIden, Query};
use sqlx::Row;
use sqlx::postgres::PgPool;
use std::collections::BTreeSet;

/// Every wall the column `wall` of `table` names, each once: the key service's list of the walls it issued, and the record's of the walls
/// it founded.
///
/// # Errors
/// `StoredIdNotSixteenBytes` or `IdNotVersion7` for a stored wall that is no id; the database library's refusal, typed.
pub(crate) async fn wall_ids(pool: &PgPool, table: impl IntoIden, wall: impl IntoIden) -> Result<BTreeSet<Uuid>, Refusal> {
    let select = Query::select().column(wall.into_iden()).from(table.into_iden()).to_owned();
    let mut walls = BTreeSet::new();
    for row in Prepared::select(&select)?.bound().fetch_all(pool).await? {
        let bytes = row.try_get::<Vec<u8>, usize>(0)?;
        let wall = base::id::from_bytes(<[u8; 16]>::try_from(bytes.as_slice()).map_err(|_not_16| UnitRefusal::StoredIdNotSixteenBytes)?)?;
        let _new = walls.insert(wall);
    }
    Ok(walls)
}
