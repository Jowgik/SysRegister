//! The places a connection takes.

use tokio::sync::OwnedSemaphorePermit;

/// The places a connection takes while it is open, one of every count it falls under. They are given back when it is dropped.
#[derive(Debug)]
pub struct Place {
    pub(super) _first: OwnedSemaphorePermit,
    pub(super) _second: Option<OwnedSemaphorePermit>,
}
