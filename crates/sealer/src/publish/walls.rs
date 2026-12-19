//! The set of walls whose key is found published.

use base::id::Uuid;
use std::collections::BTreeSet;
use std::sync::Arc;
use tokio::sync::Mutex;

/// No wall found published yet: the set a head store holds of the walls whose key it found published, shared by every clone of the
/// store, so a wall is asked of the store once a process.
#[must_use]
pub fn none_published() -> Arc<Mutex<BTreeSet<Uuid>>> {
    Arc::new(Mutex::new(BTreeSet::new()))
}
