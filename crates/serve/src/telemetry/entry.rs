//! One request the front answered.

use super::client::Client;
use crate::caller::Caller;
use base::id::Uuid;
use std::time::Duration;

/// One request the front answered.
#[derive(Debug, Clone)]
pub struct Entry {
    pub(super) id: Uuid,
    /// The front's time when it answered, read as microseconds when it is shown (`ClockBeforeEpoch` for one before 1970).
    pub(super) at: std::time::SystemTime,
    pub(super) method: String,
    pub(super) route: Option<String>,
    pub(super) status: u16,
    pub(super) took: Duration,
    /// The caller the first proof that held proved.
    pub(super) of: Option<Caller>,
    pub(super) client: Client,
}
