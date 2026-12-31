//! What a wall's callers and its decider share of the reading task.

use super::reading::Reading;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use tokio::sync::{Notify, watch};
use tokio::task::JoinHandle;

/// What a wall's callers and its decider share of the reading task.
#[derive(Debug, Clone)]
pub struct Time {
    /// The reading task: it ends on its own only when every handle is dropped, so an ask that finds it ended is refused (`ask`).
    pub(super) task: Arc<JoinHandle<()>>,
    pub(super) asked: Arc<AtomicU64>,
    pub(super) wake: Arc<Notify>,
    pub(super) latest: watch::Receiver<Reading>,
}
