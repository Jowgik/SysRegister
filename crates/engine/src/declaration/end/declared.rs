//! The place of a declaration in its transaction.

use base::id::Uuid;

/// A declaration that can be ended: its place in its transaction.
pub trait Declared {
    /// The wall.
    fn wall(&self) -> Uuid;

    /// The transaction that declared.
    fn tx(&self) -> Uuid;

    /// The line within the transaction.
    fn line(&self) -> i64;
}
