//! A wall to be founded with a keeper, as it stands.

use base::id::Uuid;

/// A wall the front is to found with a keeper, as it stands.
#[derive(Debug, Clone)]
pub enum Ground {
    /// Issued and not founded.
    Issued,
    /// Founded by this keeper in an earlier call, whose founding act's transaction its key's row names.
    Founded {
        /// The founding act's transaction.
        founding: Uuid,
    },
}
