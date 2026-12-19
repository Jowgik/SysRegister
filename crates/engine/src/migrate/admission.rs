//! Deciding whether a build may run on a database.

use super::compat::Compat;
use super::recorded::Recorded;
use crate::refusal::Refusal;
use crate::store::Prepared;
use sea_query::{Expr, ExprTrait, Order, Query};
use sqlx::PgConnection;
use sqlx::Row as _;
use sqlx::migrate::Migrator;

impl Compat {
    /// Whether the build that holds `migrator` may run on the database of `connection`: it may unless the database holds a step
    /// marked breaking that `migrator` does not hold. The caller holds the migrator's lock, so no build applies a step between
    /// this read and its own run, and the migrations table exists. Nothing is written.
    ///
    /// The verdict column is read only for a step the database holds and `migrator` does not. A database with no such step
    /// predates the column (`Compat::column_step`), so this read cannot meet a missing column: every recorded step is one this build
    /// holds, and the release that adds the column is the first that writes a verdict.
    ///
    /// # Errors
    /// `MigrationBreaking` naming the first breaking step the database holds and `migrator` does not; `MigrationVerdict` for a
    /// recorded verdict absent or unknown; the database library's refusal, typed.
    pub(super) async fn admit(connection: &mut PgConnection, migrator: &Migrator) -> Result<(), Refusal> {
        let mut select = Query::select();
        let _rows = select.column(Recorded::Version).from(Recorded::Table).order_by(Recorded::Version, Order::Asc);
        let mut unheld = Vec::new();
        for row in Prepared::select(&select)?.bound().fetch_all(&mut *connection).await? {
            let version = row.try_get::<i64, usize>(0)?;
            if !migrator.version_exists(version) {
                unheld.push(version);
            }
        }
        for version in unheld {
            let mut select = Query::select();
            let _row = select.column(Recorded::Compat).from(Recorded::Table).and_where(Expr::col(Recorded::Version).eq(version));
            let Some(row) = Prepared::select(&select)?.bound().fetch_optional(&mut *connection).await? else {
                return Err(Refusal::MigrationMissing(version));
            };
            let recorded = row.try_get::<Option<String>, usize>(0)?;
            match Self::read(version, recorded.as_deref())? {
                Self::Breaking => return Err(Refusal::MigrationBreaking(version)),
                Self::Compatible => {}
            }
        }
        Ok(())
    }
}
