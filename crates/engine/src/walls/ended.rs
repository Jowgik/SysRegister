//! The end of a database transaction that only read.

use crate::refusal::Refusal;
use crate::store::{Walled, Work};

/// What a transaction that only read came to, from its `read` and how its rollback went: the one rule of such an end, so the refusal of
/// the read and the refusal of the rollback are both kept when both come (`Refusal::Undoing`).
fn came<T>(read: Result<T, Refusal>, unrolled: Result<(), Refusal>) -> Result<T, Refusal> {
    match (read, unrolled) {
        (read, Ok(())) => read,
        (Ok(_read), Err(unrolled)) => Err(unrolled),
        (Err(cause), Err(unrolled)) => Err(Refusal::undoing(cause, unrolled)),
    }
}

impl Work {
    /// A database transaction that only read, rolled back, with what it read.
    ///
    /// # Errors
    /// `read`'s own refusal; the rollback's; `Undoing` with both.
    pub(crate) async fn ended<T>(self, read: Result<T, Refusal>) -> Result<T, Refusal> {
        came(read, self.rollback().await)
    }
}

impl Walled<'_> {
    /// A database transaction that only read, rolled back, with what it read, where no wall's key was asked for.
    ///
    /// # Errors
    /// As `Work::ended`.
    pub(crate) async fn ended<T>(self, read: Result<T, Refusal>) -> Result<T, Refusal> {
        came(read, self.rollback().await)
    }
}
