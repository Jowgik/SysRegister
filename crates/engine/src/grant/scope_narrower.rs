//! Whether a scope is no wider than another.

use crate::grant::clause::Clause;
use crate::grant::scope::Clauses;

impl Clauses {
    /// Whether every act within this scope is an act within `held`, proven clause by clause from what `Clauses::judge` asks of an act:
    /// each clause of `held` is met by a clause of this scope that is no wider (`Clause::no_wider_than`). An act within a scope meets
    /// all of its clauses, so one clause that is no wider is proof enough. An open `held` limits nothing, so every scope is within it;
    /// an open scope is within an open `held` alone. A limit that is not proven met is not met.
    pub(super) fn no_wider_than(&self, held: &Self) -> bool {
        held.clauses().all(|limit| self.clauses().any(|clause| clause.no_wider_than(limit)))
    }
}

impl Clause {
    /// Whether every act this clause admits is one `held` admits, each clause by what `Clauses::judge` reads of the act:
    ///
    /// - Kind: every unit the act touches is of the kind named, so only the same kind is no wider.
    /// - Fields: every fact the act states is among the attributes named, so a part of the held attributes, or all of them, is no wider.
    /// - Holds: the rule holds of every unit the act starts or changes. The same rule gives the same answer; whether one rule implies
    ///   another is not proven here, so any other rule is wider.
    /// - Moves: the act moves at most an amount of one measure, so the same measure with the same amount or less is no wider.
    ///
    /// Clauses of two cases read different things of an act, so neither is proof of the other.
    fn no_wider_than(&self, held: &Self) -> bool {
        match (self, held) {
            (Self::Kind(given), Self::Kind(own)) => given == own,
            (Self::Fields(given), Self::Fields(own)) => given.is_subset(own),
            (Self::Holds(given), Self::Holds(own)) => given == own,
            (Self::Moves { measure: given, at_most }, Self::Moves { measure: own, at_most: most }) => given == own && at_most <= most,
            (Self::Kind(_), Self::Fields(_) | Self::Holds(_) | Self::Moves { .. })
            | (Self::Fields(_), Self::Kind(_) | Self::Holds(_) | Self::Moves { .. })
            | (Self::Holds(_), Self::Kind(_) | Self::Fields(_) | Self::Moves { .. })
            | (Self::Moves { .. }, Self::Kind(_) | Self::Fields(_) | Self::Holds(_)) => false,
        }
    }
}
