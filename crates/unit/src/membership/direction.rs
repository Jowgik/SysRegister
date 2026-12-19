//! How the nodes of a membership kind give direction.

use crate::refusal::Refusal;

/// How a kind's nodes give direction: by none, or by nesting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Direction {
    /// No direction: every member of a node is alike.
    Flat,
    /// One special member sits in the outer node beside the inner node; the rest sit in the inner node.
    Nested,
}

base::numbered!(Direction, number, Refusal::BodyMalformed, Flat = 1, Nested = 2);
