//! A wall with its first agent.

use base::id::Uuid;

/// A wall and its first agent.
#[derive(Debug, Clone)]
pub struct Home {
    pub(super) wall: Uuid,
    pub(super) agent: Uuid,
}
