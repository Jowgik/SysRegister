//! Leaves (founder-rulings.md#hash-and-seal, "an empty table is absent"): the leaves one commit wrote in one table, at least
//! one, in the order written. "A table has at least one leaf" is held here by the type, checked once at the one parser; a
//! tree, a written commit and a block take this type and check nothing again.

use crate::count;
use crate::refusal::Refusal;


/// One leaf or more, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leaves {
    first: [u8; 32],
    rest: Vec<[u8; 32]>,
}

/// A table's list of leaves as a commit wrote it: none, so the table is absent from the commit ("an empty table is absent"), or
/// its leaves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Listed {
    /// The commit wrote no leaf in the table.
    Empty,
    /// The leaves it wrote.
    Leaves(Leaves),
}

impl Leaves {
    /// One leaf and the leaves after it, in order: a list that cannot be empty, so nothing is checked.
    #[must_use]
    pub const fn of(first: [u8; 32], rest: Vec<[u8; 32]>) -> Self {
        Self { first, rest }
    }

    /// Leaves from the engine's list.
    ///
    /// # Errors
    /// `TableWithoutLeaves` when the list is empty: a table with none is absent, never a stand-in.
    pub fn parse(leaves: Vec<[u8; 32]>) -> Result<Self, Refusal> {
        match Self::listed(leaves) {
            Listed::Leaves(listed) => Ok(listed),
            Listed::Empty => Err(Refusal::TableWithoutLeaves),
        }
    }

    /// What the engine's list of a table's leaves holds, split once into its first leaf and the rest: none, or its leaves.
    #[must_use]
    pub fn listed(leaves: Vec<[u8; 32]>) -> Listed {
        let mut all = leaves.into_iter();
        match all.next() {
            Some(first) => Listed::Leaves(Self::of(first, all.collect())),
            None => Listed::Empty,
        }
    }

    /// The first leaf.
    #[must_use]
    pub const fn first(&self) -> [u8; 32] {
        self.first
    }

    /// How many leaves, 1 or more.
    ///
    /// # Errors
    /// `CountBeyondRange` when the length does not fit this machine's length.
    pub fn length(&self) -> Result<usize, Refusal> {
        self.rest.len().checked_add(1).ok_or(Refusal::CountBeyondRange)
    }

    /// How many leaves, as a count.
    ///
    /// # Errors
    /// `CountBeyondRange` when the length does not fit 63 bits.
    pub fn count(&self) -> Result<i64, Refusal> {
        count::of_len(self.length()?)
    }

    /// The leaf at `index`, from 0.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&[u8; 32]> {
        match index.checked_sub(1) {
            None => Some(&self.first),
            Some(after_first) => self.rest.get(after_first),
        }
    }

    /// The leaves in order.
    pub fn iter(&self) -> impl Iterator<Item = &[u8; 32]> {
        std::iter::once(&self.first).chain(self.rest.iter())
    }

    /// Each leaf made another by `change`, in order.
    pub(crate) fn map(&self, change: impl Fn([u8; 32]) -> Result<[u8; 32], Refusal>) -> Result<Self, Refusal> {
        let mut rest = Vec::with_capacity(self.rest.len());
        for leaf in &self.rest {
            rest.push(change(*leaf)?);
        }
        Ok(Self { first: change(self.first)?, rest })
    }

    /// The level above in a Merkle tree: neighbours paired by `node`, an unpaired last carried up as it is; `Root` when
    /// there is one leaf, which is the root.
    pub(crate) fn above(&self, node: impl Fn([u8; 32], [u8; 32]) -> Result<[u8; 32], Refusal>) -> Result<Level, Refusal> {
        match self.rest.split_first() {
            None => Ok(Level::Root),
            Some((second, tail)) => {
                let first = node(self.first, *second)?;
                let mut rest = Vec::with_capacity(tail.len().div_ceil(2));
                let mut nodes = tail.iter();
                while let Some(left) = nodes.next() {
                    match nodes.next() {
                        Some(right) => rest.push(node(*left, *right)?),
                        None => rest.push(*left),
                    }
                }
                Ok(Level::Above(Self { first, rest }))
            }
        }
    }
}

/// What is above a level of a Merkle tree: nothing, when the level is the one root, or the level above it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Level {
    /// The level is one leaf: the root.
    Root,
    /// The level above.
    Above(Leaves),
}
