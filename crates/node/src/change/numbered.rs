//! A change the roster numbered.

use super::step::Step;
use crate::member::Member;
use base::id::Uuid;

/// A draft the roster numbered: the sequence of its (node, member), the place of its node and the count after it. Made by the
/// roster through `Numbered::checked`, or from a stored row's columns through `Numbered::of`, which `Change::stored` holds to
/// the row's leaf.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Numbered {
    pub(super) member: Member,
    pub(super) node: Uuid,
    pub(super) step: Step,
    pub(super) sequence: i64,
    pub(super) place: i64,
    pub(super) count_after: i64,
}

impl Numbered {
    /// A change read back from the store's row: its numbers as stored, held to nothing here (`Roster::next` and the seal hold
    /// each stored row to the row before it). The read path's door, `Change::stored` and `Changes::assemble`.
    #[must_use]
    pub const fn of(member: Member, node: Uuid, step: Step, sequence: i64, place: i64, count_after: i64) -> Self {
        Self { member, node, step, sequence, place, count_after }
    }

    /// The sequence of the change among those of its (node, member).
    #[must_use]
    pub const fn sequence(&self) -> i64 {
        self.sequence
    }

    /// The place of the change among those of its node.
    #[must_use]
    pub const fn place(&self) -> i64 {
        self.place
    }

    /// The node's count after the change.
    #[must_use]
    pub const fn count_after(&self) -> i64 {
        self.count_after
    }
}
