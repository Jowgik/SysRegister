//! How much of an act an expansion asks for.

use crate::operations::bound::Bound;
use crate::refusal::Refusal;
use transaction::ceiling;
use transaction::refusal::Refusal as TransactionRefusal;

/// The paths, facts, memberships and starts an expansion asks for, counted as the act counts them (`transaction::ceiling`): a start's
/// state counts with its start, so only the facts a step states are facts here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asks {
    paths: usize,
    facts: usize,
    memberships: usize,
    starts: usize,
}

impl Asks {
    /// Nothing asked.
    pub(super) const NOTHING: Self = Self { paths: 0, facts: 0, memberships: 0, starts: 0 };

    /// What one primitive step asks.
    pub(super) const fn of(step: &Bound) -> Self {
        match step {
            Bound::Start { facts, .. } => Self { paths: 0, facts: facts.len(), memberships: 0, starts: 1 },
            Bound::Join { members, facts, .. } => Self { paths: 0, facts: facts.len(), memberships: members.len(), starts: 0 },
            Bound::JoinInto { members, .. } => Self { paths: 0, facts: 0, memberships: members.len(), starts: 0 },
            Bound::Path { .. } => Self { paths: 1, facts: 0, memberships: 0, starts: 0 },
            Bound::State { facts, .. } | Bound::Retract { facts, .. } => Self { paths: 0, facts: facts.len(), memberships: 0, starts: 0 },
            Bound::Leave { .. } => Self { paths: 0, facts: 0, memberships: 1, starts: 0 },
        }
    }

    /// Each count joined with the other's by `joined`; a count past `usize` is over its own ceiling.
    fn with(&self, other: &Self, joined: impl Fn(usize, usize) -> Option<usize>) -> Result<Self, Refusal> {
        Ok(Self {
            paths: joined(self.paths, other.paths).ok_or(TransactionRefusal::PathsOverCeiling)?,
            facts: joined(self.facts, other.facts).ok_or(TransactionRefusal::FactsOverCeiling)?,
            memberships: joined(self.memberships, other.memberships).ok_or(TransactionRefusal::MembershipsOverCeiling)?,
            starts: joined(self.starts, other.starts).ok_or(TransactionRefusal::StartsOverCeiling)?,
        })
    }

    /// This and `other` together.
    ///
    /// # Errors
    /// The ceiling's own refusal of a count past `usize`.
    pub(super) fn plus(&self, other: &Self) -> Result<Self, Refusal> {
        self.with(other, usize::checked_add)
    }

    /// This, `times` times.
    ///
    /// # Errors
    /// The ceiling's own refusal of a count past `usize`.
    pub(super) fn times(&self, times: usize) -> Result<Self, Refusal> {
        self.with(&Self { paths: times, facts: times, memberships: times, starts: times }, usize::checked_mul)
    }

    /// The counts held to the ceiling of one act by its one rule (`Within::of`), whole, in its own order.
    ///
    /// # Errors
    /// `PathsOverCeiling`, `FactsOverCeiling`, `MembershipsOverCeiling` or `StartsOverCeiling`, the act's own.
    pub(super) fn within(&self) -> Result<ceiling::Within, Refusal> {
        Ok(ceiling::Within::of(self.paths, self.facts, self.memberships, self.starts)?)
    }
}
