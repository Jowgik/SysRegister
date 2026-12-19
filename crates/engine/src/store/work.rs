//! One database transaction of one wall.

use super::around::Around;
use super::clock::Clock;
use super::walled::Walled;
use crate::keys::KeyService;
use base::id::Uuid;
use std::sync::Arc;
use store::tag::WallKey;

/// One database transaction of one wall: the statements of one command, applied whole or not at all, every read of it held
/// to the wall's rows. It can insert and select, and nothing else, since it takes only a `Prepared`. It holds the wall's key
/// from the key service: every row it inserts is tagged under it and every row it selects is checked (design.md E4), so a row
/// can be written only with its tag and used only when its tag holds.
#[derive(Debug)]
pub struct Work {
    pub(super) key: WallKey,
    pub(super) keys: Arc<dyn KeyService>,
    /// The transaction, held to its wall in the database too.
    pub(super) transaction: Walled<'static>,
    pub(super) around: Around,
    /// The database's time, read once: `CURRENT_TIMESTAMP` is the start of the transaction, the same for every read in it.
    pub(super) clock: Clock,
}

impl Work {
    /// The wall this transaction serves.
    #[must_use]
    pub(crate) const fn wall(&self) -> Uuid {
        self.transaction.wall()
    }
}
