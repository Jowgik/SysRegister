//! Holds how many units stand on one side of one node or one member.

use super::placed::Placed;
use base::id::Uuid;
use operators::refusal::Refusal;
use operators::rule::Headcount;
use std::collections::BTreeSet;

/// The members of one node, or the nodes one member is in, counted by kind and state (ADR 0020, decision 5). Those whose stored rows
/// give no state in the clear (`Placed::Unread`) are named beside the count, so each is read when the count is asked for and none is
/// counted by a guess or left out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tallied {
    heads: Headcount,
    unread: BTreeSet<Uuid>,
}

impl Tallied {
    /// None counted.
    pub(super) const fn none() -> Self {
        Self { heads: Headcount::none(), unread: BTreeSet::new() }
    }

    /// The count of those whose kind and state are known.
    pub(super) const fn heads(&self) -> &Headcount {
        &self.heads
    }

    /// Those whose state the stored rows do not give.
    pub(super) const fn unread(&self) -> &BTreeSet<Uuid> {
        &self.unread
    }

    /// Whether nothing is counted and nothing is named.
    pub(super) fn is_empty(&self) -> bool {
        self.heads.total() == 0 && self.unread.is_empty()
    }

    /// `id`, standing as `placed`, counted.
    ///
    /// # Errors
    /// `CountOverflows` for a count past the range of its integer, or an id named already.
    pub(super) fn join(&mut self, id: Uuid, placed: &Placed) -> Result<(), Refusal> {
        match placed {
            Placed::At { kind, state } => self.heads.join(kind, state),
            Placed::Unread => {
                if self.unread.insert(id) { Ok(()) } else { Err(Refusal::CountOverflows) }
            }
        }
    }

    /// `id`, counted as `placed`, counted no more.
    ///
    /// # Errors
    /// `CountOverflows` when it is not counted so: a count is never below zero.
    pub(super) fn leave(&mut self, id: Uuid, placed: &Placed) -> Result<(), Refusal> {
        match placed {
            Placed::At { kind, state } => self.heads.leave(kind, state),
            Placed::Unread => {
                if self.unread.remove(&id) { Ok(()) } else { Err(Refusal::CountOverflows) }
            }
        }
    }
}
