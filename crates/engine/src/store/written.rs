//! The rows an insert wrote, counted against the rows it states.

use super::prepared::Prepared;
use crate::refusal::Refusal;
use sqlx::postgres::{PgExecutor, PgQueryResult};

/// That `done`, the database's answer to an insert of `stated` rows, counts that many: a rule or a trigger on the table can write none
/// and answer with no error.
///
/// # Errors
/// `RowNotFound` for any other count.
pub(super) fn counted(done: &PgQueryResult, stated: u64) -> Result<(), Refusal> {
    if done.rows_affected() == stated { Ok(()) } else { Err(Refusal::RowNotFound) }
}

impl Prepared {
    /// This insert of one row run through `executor`, its row written: the one sender of an insert that carries no tag slot.
    ///
    /// # Errors
    /// `RowNotFound` when the database answers that it wrote no row; the database library's refusal, typed.
    pub(crate) async fn one_written<'c>(&self, executor: impl PgExecutor<'c>) -> Result<(), Refusal> {
        counted(&self.bound().execute(executor).await?, 1)
    }
}
