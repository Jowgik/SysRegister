//! Sending a fixed statement.

use super::Statement;
use crate::refusal::Refusal;
use crate::store::Prepared;
use sqlx::postgres::PgConnection;

pub(super) async fn sent(host: &mut PgConnection, statement: Statement) -> Result<(), Refusal> {
    let _done = Prepared::login(&statement)?.bound().execute(host).await?;
    Ok(())
}
