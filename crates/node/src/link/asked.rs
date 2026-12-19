//! The memberships a request asks.

use super::beginning::Beginning;
use super::held::Held;
use super::meeting::Meeting;
use crate::change::{Draft, Step};
use crate::fact::Ask;
use crate::member::Member;
use base::id::Uuid;
use std::collections::BTreeSet;

/// The memberships a request asks: joins, leaves and nodes begun, in the order asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub(super) drafts: Vec<Draft>,
    pub(super) begun: Vec<Beginning>,
}

impl Asked {
    /// A request that changes no membership.
    #[must_use]
    pub const fn none() -> Self {
        Self { drafts: Vec::new(), begun: Vec::new() }
    }

    /// `member` joins `node`.
    #[must_use]
    pub fn joining(mut self, member: &impl Held, node: &impl Meeting) -> Self {
        self.drafts.push(Draft::join(member.member(), node.node()));
        self
    }

    /// `member` leaves `node`.
    #[must_use]
    pub fn leaving(mut self, member: &impl Held, node: &impl Meeting) -> Self {
        self.drafts.push(Draft::leave(member.member(), node.node()));
        self
    }

    /// The request begins this node, its members joining it.
    #[must_use]
    pub fn beginning(mut self, node: Beginning) -> Self {
        self.begun.push(node);
        self
    }

    /// The joins and leaves the request asks, in the order asked: the member, the node and whether it joins or leaves.
    #[must_use]
    pub fn steps(&self) -> Vec<(Member, Uuid, Step)> {
        self.drafts.iter().map(|draft| (draft.member(), draft.node(), draft.step())).collect()
    }

    /// A join or a leave a stored command held (recorded, design.md section 9), added in its place.
    #[must_use]
    pub fn restored_step(mut self, member: Member, node: Uuid, step: Step) -> Self {
        self.drafts.push(match step {
            Step::Join => Draft::join(member, node),
            Step::Leave => Draft::leave(member, node),
        });
        self
    }

    /// The nodes the request begins, in the order asked.
    #[must_use]
    pub fn begun(&self) -> &[Beginning] {
        &self.begun
    }

    /// The steps the request takes, once each: a node it begins is joined by its members.
    #[must_use]
    pub fn takes(&self) -> BTreeSet<Step> {
        let begins = self.begun.first().map(|_begun| Step::Join);
        self.drafts.iter().map(Draft::step).chain(begins).collect()
    }

    /// Whether the request changes no membership and begins no node.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.drafts.is_empty() && self.begun.is_empty()
    }

    /// The nodes the changes name and the ids of the nodes the request begins, once each: the ones the engine must find. A
    /// node the request begins is found only when its id is held already, which `admit` refuses.
    #[must_use]
    pub fn nodes(&self) -> Vec<Uuid> {
        let named: BTreeSet<Uuid> = self.drafts.iter().map(|draft| draft.node()).chain(self.begun_ids()).collect();
        named.into_iter().collect()
    }

    /// The ids the nodes the request begins take, once each: the engine finds which of them its wall holds as a unit.
    #[must_use]
    pub fn new_ids(&self) -> Vec<Uuid> {
        self.begun_ids().into_iter().collect()
    }

    /// The (node, member) pairs the request's joins and leaves name, in the order asked: the pairs whose last rows the engine
    /// reads. A node the request begins has none.
    #[must_use]
    pub fn touched(&self) -> Vec<(Uuid, Member)> {
        self.drafts.iter().map(|draft| (draft.node(), draft.member())).collect()
    }

    /// The members the request names, once each, but for the nodes it begins itself: the ones the engine must find.
    #[must_use]
    pub fn members(&self) -> Vec<Member> {
        let begun = self.begun_ids();
        let named: BTreeSet<Member> = self
            .drafts
            .iter()
            .map(|draft| draft.member())
            .chain(self.begun.iter().flat_map(|node| node.members.iter().cloned()))
            .filter(|member| !matches!(member, Member::Node(id) if begun.contains(id)))
            .collect();
        named.into_iter().collect()
    }

    /// The facts the nodes the request begins are asked to state, as asked.
    #[must_use]
    pub fn begun_facts(&self) -> Vec<Ask> {
        self.begun.iter().flat_map(|node| node.facts.iter().cloned()).collect()
    }

    pub(super) fn begun_ids(&self) -> BTreeSet<Uuid> {
        self.begun.iter().map(|node| node.id).collect()
    }
}
