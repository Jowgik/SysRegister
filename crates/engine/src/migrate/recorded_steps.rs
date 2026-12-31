//! The read of every recorded step beside its verdict.

use super::compat::Compat;
use super::recorded::Recorded;
use crate::refusal::Refusal;
use crate::store::Prepared;
use sea_query::{Order, Query};
use sqlx::PgConnection;
use sqlx::Row as _;

impl Compat {
    /// Every recorded step's number: the read a pre-column step makes of the migrations table, which holds no verdict column
    /// until `Compat::column_step` runs. Sent through the store's typed statement, never as SQL text.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub(crate) async fn versions(connection: &mut PgConnection) -> Result<Vec<i64>, Refusal> {
        let mut select = Query::select();
        let _rows = select.column(Recorded::Version).from(Recorded::Table).order_by(Recorded::Version, Order::Asc);
        let mut versions = Vec::new();
        for row in Prepared::select(&select)?.bound().fetch_all(&mut *connection).await? {
            versions.push(row.try_get::<i64, usize>(0)?);
        }
        Ok(versions)
    }

    /// Every recorded step and the verdict its row carries, or none when the row has it absent: the read the schema's tests
    /// make of the column `Compat::admit` decides from. Sent through the store's typed statement, never as SQL text.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub async fn recorded(connection: &mut PgConnection) -> Result<Vec<(i64, Option<String>)>, Refusal> {
        let mut select = Query::select();
        let _rows = select.columns([Recorded::Version, Recorded::Compat]).from(Recorded::Table).order_by(Recorded::Version, Order::Asc);
        let mut recorded = Vec::new();
        for row in Prepared::select(&select)?.bound().fetch_all(&mut *connection).await? {
            recorded.push((row.try_get::<i64, usize>(0)?, row.try_get::<Option<String>, usize>(1)?));
        }
        Ok(recorded)
    }
}
