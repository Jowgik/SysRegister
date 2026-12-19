//! What a walk found.

use base::id::Uuid;

/// What a walk found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Walk {
    pub(super) reached: Vec<Uuid>,
    pub(super) deepest: usize,
    pub(super) shape: Shape,
    pub(super) reentered: bool,
}

/// What a walk met along its paths: no node twice on one path, or a loop among nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shape {
    /// No path entered a node already on it.
    Tree,
    /// A path met a node already on it.
    Looped,
}

impl Walk {
    /// The nodes entered, the start first, in the order first entered.
    #[must_use]
    pub fn reached(&self) -> &[Uuid] {
        &self.reached
    }

    /// The deepest level entered along a path of the walk: the start is level 0.
    #[must_use]
    pub const fn deepest(&self) -> usize {
        self.deepest
    }

    /// Whether the walk met a node already on its own path: a loop among nodes.
    #[must_use]
    pub fn shape(&self) -> Shape {
        self.shape.clone()
    }

    /// Whether an ancestor path entered the walk's start again: the start lies on a loop among nodes, not only above one.
    #[must_use]
    pub const fn loops_at_start(&self) -> bool {
        self.reentered
    }
}
