//! What one batch did to the root.

use super::path_node::Node;

/// What one batch did: the root after it, and every node whose hash it changed, lowest level first: the path the engine
/// persists once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applied {
    pub(super) root: [u8; 32],
    pub(super) path: Vec<Node>,
}

impl Applied {
    /// The wall's root after the batch.
    #[must_use]
    pub const fn root(&self) -> [u8; 32] {
        self.root
    }

    /// The nodes the batch changed.
    #[must_use]
    pub fn path(&self) -> &[Node] {
        &self.path
    }
}
