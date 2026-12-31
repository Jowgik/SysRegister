//! The counts a listener's open connections fall under.

use super::place::Place;
use base::limits::SERVER_CONNECTIONS;
use std::num::NonZeroUsize;
use std::sync::Arc;
use tokio::sync::{Semaphore, TryAcquireError};

/// The counts a listener's open connections fall under: its own, and one it shares with other listeners when it has one (the gates of a
/// host share the host's).
#[derive(Debug, Clone)]
pub struct Counts {
    own: Arc<Semaphore>,
    shared: Option<Arc<Semaphore>>,
}

impl Counts {
    /// A count of the listener's own, of at most `most` open connections.
    #[must_use]
    pub fn own(most: NonZeroUsize) -> Self {
        Self { own: Arc::new(Semaphore::new(most.get())), shared: None }
    }

    /// The count of an HTTP server of the engine's own, of at most `SERVER_CONNECTIONS` open connections.
    #[must_use]
    pub fn server() -> Self {
        Self { own: Arc::new(Semaphore::new(SERVER_CONNECTIONS)), shared: None }
    }

    /// The listener's own count beside `shared`, which other listeners count in too.
    #[must_use]
    pub fn beside(self, shared: &Arc<Semaphore>) -> Self {
        Self { own: self.own, shared: Some(Arc::clone(shared)) }
    }

    /// The room for one more connection, or the count that has none.
    pub(super) fn place(&self) -> Result<Place, TryAcquireError> {
        let first = Arc::clone(&self.own).try_acquire_owned()?;
        let second = match &self.shared {
            Some(shared) => Some(Arc::clone(shared).try_acquire_owned()?),
            None => None,
        };
        Ok(Place { _first: first, _second: second })
    }
}
