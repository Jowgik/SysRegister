//! One membership change of a transaction.

use super::numbered::Numbered;
use super::step::Step;
use crate::member::Member;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::{Lent, Read};
use record::line;
use std::marker::PhantomData;

/// One membership change of a transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change<M = Lent> {
    pub(super) wall: Uuid,
    pub(super) transaction: Uuid,
    pub(super) line: i64,
    pub(super) node: Uuid,
    pub(super) member: Member,
    pub(super) step: Step,
    pub(super) sequence: i64,
    pub(super) place: i64,
    pub(super) count_after: i64,
    pub(super) leaf: [u8; 32],
    pub(super) mark: PhantomData<M>,
}

impl Change<Read> {
    /// A membership change read back from the store, its line through its own parser. Its leaf is the stored one, held to
    /// its fields by the seal's reading.
    ///
    /// # Errors
    /// `ChangeLineOutOfOrder` when the line is below 1.
    pub fn stored(wall: Uuid, transaction: Uuid, line: i64, numbered: Numbered, leaf: [u8; 32]) -> Result<Self, Refusal> {
        let Numbered { member, node, step, sequence, place, count_after } = numbered;
        let line = line::parse(line).map_err(|_below_one| Refusal::ChangeLineOutOfOrder)?;
        Ok(Self { wall, transaction, line, node, member, step, sequence, place, count_after, leaf, mark: PhantomData })
    }
}

impl<M> Change<M> {
    /// The change as the store holds it once written: a read row, never lent again.
    #[must_use]
    pub fn kept(&self) -> Change<Read> {
        Change {
            wall: self.wall,
            transaction: self.transaction,
            line: self.line,
            node: self.node,
            member: self.member.clone(),
            step: self.step.clone(),
            sequence: self.sequence,
            place: self.place,
            count_after: self.count_after,
            leaf: self.leaf,
            mark: PhantomData,
        }
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The transaction that made it.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.transaction
    }

    /// The line.
    #[must_use]
    pub const fn line(&self) -> i64 {
        self.line
    }

    /// The node.
    #[must_use]
    pub const fn node(&self) -> Uuid {
        self.node
    }

    /// The member.
    #[must_use]
    pub fn member(&self) -> Member {
        self.member.clone()
    }

    /// Join or leave.
    #[must_use]
    pub fn step(&self) -> Step {
        self.step.clone()
    }

    /// The sequence of this change among those of its (node, member).
    #[must_use]
    pub const fn sequence(&self) -> i64 {
        self.sequence
    }

    /// The place of this change among those of its node.
    #[must_use]
    pub const fn place(&self) -> i64 {
        self.place
    }

    /// The node's count after this change.
    #[must_use]
    pub const fn count_after(&self) -> i64 {
        self.count_after
    }

    /// The change's own leaf.
    #[must_use]
    pub const fn leaf(&self) -> [u8; 32] {
        self.leaf
    }
}
