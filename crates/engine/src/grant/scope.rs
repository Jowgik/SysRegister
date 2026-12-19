//! The scope a grant is held within.

use crate::grant::clause::Clause;

/// The clauses of a scope: none, or a first and the rest. A scope with no clause is open: the grant is the operation alone, as
/// every grant was before a scope existed. A limited scope holds its first clause apart from the rest, so a limited scope with
/// no clause cannot be made. It is made only by `open`, `within` and `decode`, and read through `clauses`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Clauses {
    /// No clause: the scope limits nothing.
    Open,
    /// At least one clause, all of which must hold.
    Limited {
        /// The first clause given.
        first: Clause,
        /// The clauses given after it, in order.
        rest: Vec<Clause>,
    },
}

impl Clauses {
    /// The scope that limits nothing.
    #[must_use]
    pub const fn open() -> Self {
        Self::Open
    }

    /// This scope with one clause more.
    #[must_use]
    pub fn within(self, clause: Clause) -> Self {
        match self {
            Self::Open => Self::Limited { first: clause, rest: Vec::new() },
            Self::Limited { first, mut rest } => {
                rest.push(clause);
                Self::Limited { first, rest }
            }
        }
    }

    /// The clauses, in the order given.
    pub fn clauses(&self) -> impl Iterator<Item = &Clause> {
        let (first, rest) = match self {
            Self::Open => (None, &[][..]),
            Self::Limited { first, rest } => (Some(first), rest.as_slice()),
        };
        first.into_iter().chain(rest)
    }
}
