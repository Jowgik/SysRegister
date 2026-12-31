//! The read ceiling of one graph read.

use super::tree::{NodeHop, Tree, UnitBranch, UnitHop};
use crate::refusal::Refusal;

/// The most hops on any path from the root.
pub const DEPTH: usize = 8;
/// The most rows one hop answers.
pub const HOP_ROWS: usize = 200;
/// The most rows one graph read answers in all.
pub const ROWS: usize = 2_000;

/// A tree under the read ceiling: made only by `Tree::bounded`, so no tree over the ceiling reaches its declarations or a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bounded {
    pub(super) tree: Tree,
    /// The most rows the tree could answer, at most `ROWS`.
    pub(super) rows: usize,
    /// The most hops on any of its paths, at most `DEPTH`.
    pub(super) depth: usize,
}

/// The rows a tree could answer so far and its deepest path, held to the ceiling as they are counted.
#[derive(Debug)]
pub struct Counted {
    rows: usize,
    deepest: usize,
}

impl Counted {
    /// `more` rows counted at `depth` hops from the root.
    fn add(&mut self, more: usize, depth: usize) -> Result<(), Refusal> {
        self.rows = self.rows.checked_add(more).ok_or(Refusal::GraphOverCeiling)?;
        self.deepest = self.deepest.max(depth);
        if self.deepest > DEPTH || self.rows > ROWS { Err(Refusal::GraphOverCeiling) } else { Ok(()) }
    }

    /// The rows under `count` units at `depth` hops from the root.
    fn units(&mut self, branch: &UnitBranch, count: usize, depth: usize) -> Result<(), Refusal> {
        let below = depth.checked_add(1).ok_or(Refusal::GraphOverCeiling)?;
        for hop in branch.hops() {
            match hop {
                UnitHop::Nodes { page, branch: nodes, .. } => {
                    let rows = count.checked_mul(page.rows()).ok_or(Refusal::GraphOverCeiling)?;
                    self.add(rows, below)?;
                    self.nodes(nodes, rows, below)?;
                }
                UnitHop::Versions { page } => self.add(count.checked_mul(page.rows()).ok_or(Refusal::GraphOverCeiling)?, below)?,
                UnitHop::AsOf { .. } => self.add(count, below)?,
            }
        }
        Ok(())
    }

    /// The rows under `count` nodes at `depth` hops from the root.
    fn nodes(&mut self, branch: &[NodeHop], count: usize, depth: usize) -> Result<(), Refusal> {
        let below = depth.checked_add(1).ok_or(Refusal::GraphOverCeiling)?;
        for hop in branch {
            match hop {
                NodeHop::Members { page, branch: units, .. } => {
                    let rows = count.checked_mul(page.rows()).ok_or(Refusal::GraphOverCeiling)?;
                    self.add(rows, below)?;
                    self.units(units, rows, below)?;
                }
                NodeHop::Inner { page, branch: inner, .. } => {
                    let rows = count.checked_mul(page.rows()).ok_or(Refusal::GraphOverCeiling)?;
                    self.add(rows, below)?;
                    self.nodes(inner, rows, below)?;
                }
            }
        }
        Ok(())
    }
}

impl Tree {
    /// The tree, under the read ceiling.
    ///
    /// # Errors
    /// `GraphOverCeiling` for a tree deeper than `DEPTH` hops, or one that could answer more than `ROWS` rows.
    pub fn bounded(self) -> Result<Bounded, Refusal> {
        let mut counted = Counted { rows: 0, deepest: 0 };
        match &self {
            Self::Unit { branch, .. } => {
                counted.add(1, 0)?;
                counted.units(branch, 1, 0)?;
            }
            Self::Kind { page, branch, .. } => {
                counted.add(page.rows(), 0)?;
                counted.units(branch, page.rows(), 0)?;
            }
            Self::Node { branch, .. } => {
                counted.add(1, 0)?;
                counted.nodes(branch, 1, 0)?;
            }
        }
        Ok(Bounded { tree: self, rows: counted.rows, depth: counted.deepest })
    }
}

impl Bounded {
    /// The tree.
    #[must_use]
    pub const fn tree(&self) -> &Tree {
        &self.tree
    }

    /// The most rows the tree could answer.
    #[must_use]
    pub const fn rows(&self) -> usize {
        self.rows
    }

    /// The most hops on any of the tree's paths.
    #[must_use]
    pub const fn depth(&self) -> usize {
        self.depth
    }
}
