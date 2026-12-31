//! Keeps the census with the rows it is read from, and answers a count from it.

use super::census::Census;
use super::placed::Placed;
use super::whole::Memory;
use crate::command::{Changed, Content, Starting};
use crate::kind_rules::act_plan::{ActPlan, Standing as KindStanding};
use crate::kind_rules::kinds::{JudgedUnder, WallKinds};
use crate::kind_rules::refusal::Rule;
use crate::refusal::Refusal;
use base::id::Uuid;
use node::change::{Changes, Step};
use node::link::Beginning;
use node::member::Member;
use node::roster::Joined;
use operators::rule::Headcount;
use std::collections::BTreeSet;

impl Memory {
    /// Each join and leave of `changes` taken into the counts (`absorb`, before a row of the act is written). A unit the act itself
    /// starts has no row kept yet, so it is counted unread until `count_act`.
    ///
    /// # Errors
    /// The operators' `CountOverflows`, as the kinds pass it up, for a leave of a member not counted or a count past its integer.
    pub(super) fn count_changes(&mut self, changes: &Changes) -> Result<(), Refusal> {
        for change in changes.as_slice() {
            match change.step() {
                Step::Join => self.count_join(change.node(), change.member().id())?,
                Step::Leave => self.census.leave(change.node(), change.member().id()).map_err(Rule::from)?,
            }
        }
        Ok(())
    }

    /// Each unit and node the applied act of `content` starts, begins or changes, counted as its kept rows now say.
    ///
    /// # Errors
    /// As `count_changes`.
    pub(crate) fn count_act(&mut self, content: &Content) -> Result<(), Refusal> {
        let started = content.starts().iter().map(Starting::unit);
        let begun = content.links().begun().iter().map(Beginning::id);
        let changed = content.changes().iter().map(|change| match change.changed() {
            Changed::Unit(id) | Changed::Node(id) => id,
        });
        let touched: BTreeSet<Uuid> = started.chain(begun).chain(changed).collect();
        for id in touched {
            let Some(was) = self.census.placed(id) else { continue };
            let now = self.stands(id);
            if *was == now {
                continue;
            }
            let (nodes, members) = (self.nodes_holding(id), self.member_ids(id));
            self.census.stand(id, now, &nodes, &members).map_err(Rule::from)?;
        }
        Ok(())
    }

    /// The census made again, whole, from the roster and the rows memory holds, under the kinds in force: at load, and when the kinds in
    /// force change, since a version may name another attribute as its units' state (`keep_kinds`).
    ///
    /// # Errors
    /// As `count_changes`.
    pub(super) fn count_again(&mut self) -> Result<(), Refusal> {
        self.census = Census::none();
        let memberships: Vec<(Uuid, Uuid)> = self.roster.memberships().map(|(node, member)| (node, member.id())).collect();
        for (node, member) in memberships {
            self.count_join(node, member)?;
        }
        Ok(())
    }

    /// The ids of the current members of `node`, read by the node's key in the roster.
    pub(super) fn member_ids(&self, node: Uuid) -> BTreeSet<Uuid> {
        match self.roster.members(node) {
            Joined::Ever(members) => members.iter().map(Member::id).collect(),
            Joined::Never => BTreeSet::new(),
        }
    }

    /// How many members `node` holds of each kind, in each state, those of `without` left out: the kept count, and each member whose state
    /// the rows seal read through `standing`, this memory or the opening of it. The census is counted under the kinds in force, so it
    /// answers for `JudgedUnder::InForce` alone; under other kinds, those an act that carries a version leaves, each member is read.
    ///
    /// # Errors
    /// The refusal of a state that cannot be read (`ActPlan::stands`); `CountOverflows`, as the kinds pass it up.
    pub(crate) fn heads_in(&self, standing: &impl KindStanding, judged: &JudgedUnder<'_>, node: Uuid, kind: &str, without: &BTreeSet<Uuid>) -> Result<Headcount, Rule> {
        match judged {
            JudgedUnder::InForce(kinds) => self.heads_kept(standing, kinds, node, without),
            JudgedUnder::Other(kinds) => ActPlan::members_read(standing, kinds, node, kind, without),
        }
    }

    /// How many nodes of the kind named `kind` the member `member` is in, in each state, those of `without` left out: as `heads_in`.
    ///
    /// # Errors
    /// As `heads_in`.
    pub(crate) fn nodes_in(&self, standing: &impl KindStanding, judged: &JudgedUnder<'_>, member: Uuid, kind: &str, without: &BTreeSet<Uuid>) -> Result<Headcount, Rule> {
        match judged {
            JudgedUnder::InForce(kinds) => self.nodes_kept(standing, kinds, member, kind, without),
            JudgedUnder::Other(kinds) => ActPlan::nodes_read(standing, kinds, member, kind, without),
        }
    }

    /// The kept count of the members of `node`, those of `without` left out, `kinds` the kinds in force (`heads_in`).
    fn heads_kept(&self, standing: &impl KindStanding, kinds: &WallKinds, node: Uuid, without: &BTreeSet<Uuid>) -> Result<Headcount, Rule> {
        let Some(kept) = self.census.members(node) else { return Ok(Headcount::none()) };
        let mut heads = kept.heads().clone();
        for id in without {
            if let Some(Placed::At { kind, state }) = self.census.placed(*id)
                && self.is_member(node, *id)
            {
                heads.leave(kind, state)?;
            }
        }
        for id in kept.unread().difference(without) {
            let (kind, state) = ActPlan::stands(standing, kinds, *id)?;
            heads.join(&kind, &state)?;
        }
        Ok(heads)
    }

    /// The kept count of the nodes of the kind named `kind` that hold `member`, those of `without` left out, `kinds` the kinds in force
    /// (`nodes_in`).
    fn nodes_kept(&self, standing: &impl KindStanding, kinds: &WallKinds, member: Uuid, kind: &str, without: &BTreeSet<Uuid>) -> Result<Headcount, Rule> {
        let Some(kept) = self.census.nodes(member) else { return Ok(Headcount::none()) };
        let mut heads = kept.heads().of_kind(kind)?;
        for id in without {
            if let Some(Placed::At { kind: named, state }) = self.census.placed(*id)
                && named == kind
                && self.is_member(*id, member)
            {
                heads.leave(named, state)?;
            }
        }
        for id in kept.unread().difference(without) {
            if standing.pin_of(*id).names(kind) {
                let (named, state) = ActPlan::stands(standing, kinds, *id)?;
                heads.join(&named, &state)?;
            }
        }
        Ok(heads)
    }

    /// `member` joins `node` in the counts, each counted as its kept rows say when no count holds it yet.
    fn count_join(&mut self, node: Uuid, member: Uuid) -> Result<(), Refusal> {
        for id in [node, member] {
            if self.census.placed(id).is_none() {
                let stands = self.stands(id);
                self.census.place(id, stands);
            }
        }
        Ok(self.census.join(node, member).map_err(Rule::from)?)
    }

    /// What `id` is counted as: the kind it is pinned to and the state its stored rows give under the kinds in force.
    fn stands(&self, id: Uuid) -> Placed {
        match ActPlan::stands(self, &self.kinds, id) {
            Ok((kind, state)) => Placed::At { kind, state },
            // Not counted by a guess: it is named in each count that holds it, and read again, with its refusal, where a count is asked for.
            Err(_unread) => Placed::Unread,
        }
    }
}
