//! What the rows of one table recompute to.

use std::collections::BTreeSet;

/// What the rows of one table of a commit recompute to: the leaves their fields give, whether a row's fields give
/// another leaf than the one it states, the refusals of rows whose fields give none, and whether a row follows a row that
/// was removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recount<R> {
    pub(super) leaves: Vec<[u8; 32]>,
    pub(super) stated: Stated,
    pub(super) refused: BTreeSet<R>,
    pub(super) following: Following,
}

/// Whether every row of a table states the leaf its fields give.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stated {
    /// Every row states its own leaf.
    Own,
    /// A row states another leaf than its fields give.
    Other,
}

/// Whether a row of a table follows a row that was removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Following {
    /// No row follows a removed one.
    Whole,
    /// A row follows a removed one: the table cannot be recomputed.
    Removed,
}

impl<R> Recount<R> {
    pub(super) const fn none() -> Self {
        Self { leaves: Vec::new(), stated: Stated::Own, refused: BTreeSet::new(), following: Following::Whole }
    }
}
