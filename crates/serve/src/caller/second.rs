//! What each caller asked in the second now.

use base::id::Uuid;
use std::collections::BTreeMap;

/// What each caller asked in the second now: that second and, for each key proven in it, its requests. A later second starts it empty.
#[derive(Debug)]
pub struct Second {
    pub(super) now: u64,
    pub(super) asked: BTreeMap<Uuid, u32>,
}

impl Second {
    /// A count of nothing asked.
    pub(crate) const fn new() -> Self {
        Self { now: 0, asked: BTreeMap::new() }
    }
}
