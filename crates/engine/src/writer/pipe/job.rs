//! A sheet to send.

use super::progress::Progress;
use super::waits::Waits;
use crate::sheet::Sheet;
use std::sync::Arc;
use tokio::sync::watch;

/// A sheet to send, and where it stands in its run.
#[derive(Debug)]
pub struct Job {
    pub(super) id: u64,
    /// The batch that must have committed before this one is sent: it writes a row this batch holds a reference to.
    pub(super) after: Waits,
    pub(super) sheet: Arc<Sheet>,
    pub(super) order: Arc<watch::Sender<Progress>>,
}
