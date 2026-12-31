//! A change as a caller asks it.

use super::step::Step;
use crate::member::Member;
use base::id::Uuid;

/// What a caller asks: a member, a node and a step. The roster numbers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    member: Member,
    node: Uuid,
    step: Step,
}

impl Draft {
    /// The member the draft joins or takes out.
    pub(crate) fn member(&self) -> Member {
        self.member.clone()
    }

    /// The node it joins or leaves.
    pub(crate) const fn node(&self) -> Uuid {
        self.node
    }

    /// Whether it joins or leaves.
    pub(crate) fn step(&self) -> Step {
        self.step.clone()
    }

    /// `member` takes `step` at `node`, as a stored command held it (`link::Asked::restored_step`).
    #[must_use]
    pub(crate) const fn restored(member: Member, node: Uuid, step: Step) -> Self {
        Self { member, node, step }
    }

    /// `member` joins `node`. Made only by a request's typed part (`link::Asked`), from a unit the caller holds.
    #[must_use]
    pub(crate) const fn join(member: Member, node: Uuid) -> Self {
        Self { member, node, step: Step::Join }
    }

    /// `member` leaves `node`. Made only by a request's typed part (`link::Asked`), from a unit the caller holds.
    #[must_use]
    pub(crate) const fn leave(member: Member, node: Uuid) -> Self {
        Self { member, node, step: Step::Leave }
    }
}
