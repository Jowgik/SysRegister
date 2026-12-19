//! The size of the database a connection is in, in bytes, read by the server's own `pg_database_size` (founder, 2026-12-04: "ok.
//! sounds good", to the fifth fixed statement read through `pg_database_size`). The statement is `Statement::Measure`, written once
//! in `crate::logins` beside the four of a product's login and sent by the one door `Prepared::login`; the server names the
//! connection's own database, so no name or value enters it from outside.
//!
//! The earlier count summed `pg_class.relpages` through a typed select, the server's estimate, which under-read `pg_database_size` by
//! 56.3 percent in the lane's run (docs/runs/2026-12-03/control/size-1-truth.log); a cap cannot rest on it.

use crate::logins::Statement;
use crate::refusal::Refusal;
use crate::store::Prepared;
use sqlx::Row;
use sqlx::postgres::PgConnection;

/// The bytes the server counts in the database `connection` is in, as `pg_database_size` reports them.
///
/// # Errors
/// The database library's refusal, typed; `ValueOutOfRange` when the count does not fit a `u64` of bytes.
pub async fn bytes(connection: &mut PgConnection) -> Result<u64, Refusal> {
    let statement = Prepared::login(&Statement::Measure)?;
    let row = statement.bound().fetch_one(connection).await?;
    let counted = row.try_get::<i64, usize>(0)?;
    u64::try_from(counted).map_err(|_negative| Refusal::ValueOutOfRange)
}
