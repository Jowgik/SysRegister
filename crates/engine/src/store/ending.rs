//! Ending a transaction whole.

use super::work::Work;
use crate::refusal::Refusal;

impl Work {
    /// Commit: every statement of this transaction becomes visible together.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub(crate) async fn commit(self) -> Result<(), Refusal> {
        self.transaction.commit().await
    }

    /// Roll back: no statement of this transaction remains.
    ///
    /// # Errors
    /// The database library's refusal, typed.
    pub(crate) async fn rollback(self) -> Result<(), Refusal> {
        self.transaction.rollback().await
    }
}
