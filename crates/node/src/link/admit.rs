//! The decision of a request against what stands.

use super::asked::Asked;
use super::beginning::Beginning;
use super::found::Found;
use super::linked::Linked;
use crate::change::Draft;
use crate::fact::{Ask, Checked};
use crate::header::Header;
use crate::member::Member;
use crate::node_unit::Node;
use crate::refusal::Refusal;
use crate::roster::Roster;
use base::id::Uuid;
use std::marker::PhantomData;

impl Asked {
    /// Decides the request against what stands, in this order: each fact a node begun is asked to state, turned by `check`
    /// into the checked fact the node takes or refused (the engine's declaration check, the one maker of its checked fact:
    /// founder-rulings.md, Decided 2026-11-15d, (6)), then a node begun under an id that is held (a node's, an act
    /// node's, a unit's, or another node's the request begins), a node begun under an id other than the one `wall`, `tx` and
    /// its position give (`Beginning::by`), a node that is no node of the wall, a node that is an act's,
    /// a member that is no unit of the wall, a membership named twice, then the roster (a join of a current member, a leave
    /// of one that is not current). The nodes begun are made by the transaction `tx` of `wall` at its time `time`, the ids
    /// and time of the header of the transaction that makes the changes.
    ///
    /// # Errors
    /// The first refusal `check` gives; then, as the node's refusal turned into `E`: `NodeIdHeld`; `NodeIdNotIssued`; the
    /// abstract unit's refusal of a derived id; `NodeUnknown`; `ActNodeTakesNoRequest`; `MemberUnknown`; `ChangeRepeated`;
    /// `AlreadyMember`; `NotMember`; the node's own refusals for a node begun.
    pub fn admit<F: Checked, E: From<Refusal>>(
        self,
        standing: &Found,
        roster: &Roster,
        wall: Uuid,
        tx: Uuid,
        time: i64,
        mut check: impl FnMut(&Ask) -> Result<F, E>,
    ) -> Result<Linked<F>, E> {
        self.admit_with_node(standing, roster, wall, tx, time, |_node, ask| check(ask))
    }

    /// As `admit`, each fact's `check` also given the id of the node it belongs to: the writer's one check seals a sensitive
    /// fact under that node's own key (`keys::ValueId::node`), which `admit` alone cannot, having no node id to give.
    ///
    /// # Errors
    /// As `admit`.
    pub fn admit_with_node<F: Checked, E: From<Refusal>>(
        self,
        standing: &Found,
        roster: &Roster,
        wall: Uuid,
        tx: Uuid,
        time: i64,
        mut check: impl FnMut(Uuid, &Ask) -> Result<F, E>,
    ) -> Result<Linked<F>, E> {
        let mut stated = Vec::with_capacity(self.begun.len());
        for node in &self.begun {
            stated.push(node.facts.iter().map(|ask| check(node.id, ask)).collect::<Result<Vec<F>, E>>()?);
        }
        self.decided(standing, roster, wall, tx, time, stated).map_err(E::from)
    }

    /// The request decided as `admit` says, each node begun stating the checked facts in `stated`, in the order the nodes
    /// are begun.
    fn decided<F: Checked>(self, standing: &Found, roster: &Roster, wall: Uuid, tx: Uuid, time: i64, stated: Vec<Vec<F>>) -> Result<Linked<F>, Refusal> {
        let begun = self.begun_ids();
        if begun.len() != self.begun.len()
            || begun.iter().any(|id| standing.nodes.contains(id) || standing.acts.contains(id) || standing.members.contains(&Member::Record(*id)))
        {
            return Err(Refusal::NodeIdHeld);
        }
        for (position, node) in self.begun.iter().enumerate() {
            if node.id != Beginning::derived(wall, tx, position)? {
                return Err(Refusal::NodeIdNotIssued);
            }
        }
        for draft in &self.drafts {
            if !begun.contains(&draft.node()) && !standing.nodes.contains(&draft.node()) {
                return Err(Refusal::NodeUnknown);
            }
            if standing.acts.contains(&draft.node()) {
                return Err(Refusal::ActNodeTakesNoRequest);
            }
        }
        let mut drafts = self.drafts;
        for node in &self.begun {
            drafts.extend(node.members.iter().map(|member| Draft::join(member.clone(), node.id)));
        }
        for draft in &drafts {
            let begun_here = matches!(draft.member(), Member::Node(id) if begun.contains(&id));
            if !begun_here && !standing.members.contains(&draft.member()) {
                return Err(Refusal::MemberUnknown);
            }
        }
        let numbered = roster.admit(&drafts)?;
        let mut nodes = Vec::with_capacity(self.begun.len());
        for (node, facts) in self.begun.into_iter().zip(stated) {
            nodes.push(Node::start(Header { wall, id: node.id, under: node.under, mark: PhantomData }, tx, time, facts)?);
        }
        Ok(Linked { numbered, nodes, changed: Vec::new() })
    }
}
