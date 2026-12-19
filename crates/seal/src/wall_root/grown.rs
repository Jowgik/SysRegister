//! The laying of changes over a tree.

use super::hashes::node_hash;
use super::path_node::Node;
use super::placement::{parting, prefix};
use super::side::Side;
use super::span::Span;
use super::tree::Tree;
use crate::refusal::Refusal;

impl Tree {
    /// This tree with `changes` laid over it: each a unit's place and its leaf's hash, by place, each once. A leaf that is
    /// new or whose hash is given again, and every branch above one, goes to `changed`; a tree no change reaches stays as it
    /// was.
    pub(super) fn grown(self, changes: &[(u128, [u8; 32])], empty: [u8; 32], changed: &mut Vec<Node>) -> Result<Self, Refusal> {
        let (Some(first), Some(last)) = (changes.first(), changes.last()) else {
            return Ok(self);
        };
        let span = self.span()?;
        let mut level = parting(first.0, last.0)?;
        if let Span::Over { level: own, any } = span {
            level = level.max(own).max(parting(any.min(first.0), any.max(last.0))?);
        }
        if level == 0 {
            // One change, at the place of this leaf or of an empty tree: the leaf is the change.
            changed.push(Node { level: 0, place: first.0, hash: first.1 });
            return Ok(Self::Leaf { at: first.0, hash: first.1 });
        }
        let at = prefix(first.0, level)?;
        let (mut lefts, mut rights) = (Vec::new(), Vec::new());
        for change in changes {
            match Side::of(change.0, level)? {
                Side::Right => rights.push(*change),
                Side::Left => lefts.push(*change),
            }
        }
        let (left, right) = match self {
            // A branch at this level: the changes go down its two sides.
            Self::Branch { level: own, left, right, .. } if own == level => (*left, *right),
            // A leaf, an empty tree, or a branch below this level: a new branch stands here, the tree on the side its ids lie.
            other @ (Self::Empty | Self::Leaf { .. } | Self::Branch { .. }) => match span {
                Span::Over { any, .. } => match Side::of(any, level)? {
                    Side::Right => (Self::Empty, other),
                    Side::Left => (other, Self::Empty),
                },
                Span::Empty => (Self::Empty, Self::Empty),
            },
        };
        let left = left.grown(&lefts, empty, changed)?;
        let right = right.grown(&rights, empty, changed)?;
        let hash = node_hash(level, left.hash(empty), right.hash(empty))?;
        changed.push(Node { level, place: at, hash });
        Ok(Self::Branch { level, at, hash, left: Box::new(left), right: Box::new(right) })
    }
}
