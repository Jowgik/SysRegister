//! What a wall's callers and its decider share of the reading task.

use super::reading::Reading;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use tokio::sync::{Notify, watch};

/// What a wall's callers and its decider share of the reading task.
#[derive(Debug, Clone)]
pub struct Time {
    pub(super) asked: Arc<AtomicU64>,
    pub(super) wake: Arc<Notify>,
    pub(super) latest: watch::Receiver<Reading>,
}
