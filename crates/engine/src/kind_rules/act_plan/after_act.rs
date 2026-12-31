//! Reads the units and the nodes of the wall as an act leaves them.

use crate::cause::Cause;
use crate::command::Content;
use crate::kind_rules::act_plan::edit::Edit;
use crate::kind_rules::act_plan::heard::Heard;
use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::pinning::Pinning;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::act_plan::stated::Stated;
use crate::kind_rules::act_plan::unopened::Unopened;
use crate::kind_rules::kinds::{JudgedUnder, WallKinds};
use crate::kind_rules::refusal::Rule;
use base::fact::FactValue;
use base::id::Uuid;
use node::change::Step;
use operators::rule::Headcount;
use record::start::Under;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use unit::membership::Node;

/// The wall as an act leaves it: what `standing` holds, with the act's starts, begun nodes, joins, leaves and facts laid over it, each
/// read by its key. A count of members is the count `standing` keeps, with only the members the act itself moves counted anew (ADR
/// 0020, decision 5), so what an act reads grows with the act and not with the nodes it touches.
#[derive(Debug)]
pub struct AfterAct<'a, S> {
    standing: &'a S,
    judged: &'a JudgedUnder<'a>,
    /// The kind each unit the act starts is realized under.
    started: BTreeMap<Uuid, Under>,
    /// The members each node the act begins is begun with.
    begun_with: BTreeMap<Uuid, BTreeSet<Uuid>>,
    /// The act's last step of each member at each node.
    steps_at: BTreeMap<Uuid, BTreeMap<Uuid, Step>>,
    /// What the act asks of the facts of each unit and node, in the order asked.
    edits: BTreeMap<Uuid, Vec<Edit>>,
    /// The members of each node the act states a fact of.
    edited_in: BTreeMap<Uuid, BTreeSet<Uuid>>,
}

impl<'a, S: Standing> AfterAct<'a, S> {
    /// The wall `standing`, judged under the kinds `judged` states, as the act of `content` leaves it.
    pub(super) fn of(content: &Content, standing: &'a S, judged: &'a JudgedUnder<'a>) -> Self {
        let started = content.starts().iter().map(|starting| (starting.unit(), starting.kind().clone())).collect();
        // A grant node is the wall's gate, judged by no kind.
        let begun = content.links().begun().iter().filter(|begun| content.grants(begun.id()).is_none());
        let begun_with = begun.map(|begun| (begun.id(), begun.members().iter().map(node::member::Member::id).collect())).collect();
        let mut steps_at: BTreeMap<Uuid, BTreeMap<Uuid, Step>> = BTreeMap::new();
        for (member, node, step) in content.links().steps() {
            let _earlier = match steps_at.entry(node) {
                Entry::Occupied(held) => held.into_mut(),
                Entry::Vacant(first) => first.insert(BTreeMap::new()),
            }
            .insert(member.id(), step);
        }
        let edits = ActPlan::edits_of(content);
        let mut edited_in: BTreeMap<Uuid, BTreeSet<Uuid>> = BTreeMap::new();
        for id in edits.keys() {
            for node in standing.nodes_holding(*id) {
                let _new = match edited_in.entry(node) {
                    Entry::Occupied(held) => held.into_mut(),
                    Entry::Vacant(first) => first.insert(BTreeSet::new()),
                }
                .insert(*id);
            }
        }
        Self { standing, judged, started, begun_with, steps_at, edits, edited_in }
    }

    /// The kinds the act is judged under.
    pub(super) const fn kinds(&self) -> &'a WallKinds {
        self.judged.kinds()
    }

    /// The facts of `id` after the act, each sensitive value opened.
    ///
    /// # Errors
    /// `Unopened` as a cause for the first value the standing cannot open.
    pub(super) fn facts(&self, id: Uuid) -> Result<BTreeMap<Uuid, FactValue>, Cause> {
        ActPlan::facts_after(&self.edits, self.standing, id)
    }

    /// The kind `member` is pinned to and the state it is in after the act: its state attribute alone is read.
    ///
    /// # Errors
    /// `NodeStateUnreadable` for a member that holds no kind or states no state; `Unopened` as a cause for a sealed state that cannot be
    /// opened; the refusal of `WallKinds::resolved`.
    pub(super) fn stands(&self, member: Uuid) -> Result<(Under, String), Cause> {
        let pin = match self.started.get(&member) {
            Some(pin) => pin.clone(),
            None => match self.standing.pin_of(member) {
                Pinning::Under(pin) => pin,
                Pinning::GrantNode | Pinning::UnknownUnit => return Err(Cause::Kind(Rule::NodeStateUnreadable)),
            },
        };
        let attribute = ActPlan::state_attribute(self.kinds(),&pin).map_err(Cause::Kind)?;
        let stated = match self.edits.get(&member).and_then(|edits| edits.iter().rfind(|edit| edit.attribute() == attribute)) {
            Some(Edit::Assert(_attribute, value)) => Stated::Holds(value.clone()),
            Some(Edit::Retract(_attribute)) => Stated::TakenBack,
            None => self.standing.fact(member, attribute),
        };
        match stated {
            Stated::Holds(value) => Ok((pin, value.text_or(Cause::Kind(Rule::NodeStateUnreadable))?.to_owned())),
            Stated::NeverStated | Stated::TakenBack => Err(Cause::Kind(Rule::NodeStateUnreadable)),
            Stated::Sealed(unopened) => Err(Unopened::cause(unopened)),
        }
    }

    /// Whether `node` holds `member` after the act.
    fn holds(&self, node: Uuid, member: Uuid) -> bool {
        match self.steps_at.get(&node).and_then(|steps| steps.get(&member)) {
            Some(Step::Join) => true,
            Some(Step::Leave) => false,
            None => match self.begun_with.get(&node) {
                Some(begun) => begun.contains(&member),
                None => self.standing.is_member(node, member),
            },
        }
    }

    /// The members of `node`, of the kind named `kind`, after the act: those it is begun with, or those it holds now, with the act's joins
    /// and leaves of it. Read only for a rule over which members they are, or over their facts.
    pub(super) fn members_of(&self, node: Uuid, kind: &str) -> BTreeSet<Uuid> {
        let mut members = match self.begun_with.get(&node) {
            Some(begun) => begun.clone(),
            None => self.standing.members_of(node, kind),
        };
        for (member, step) in self.steps_at.get(&node).into_iter().flatten() {
            match step {
                Step::Join => {
                    let _new = members.insert(*member);
                }
                Step::Leave => {
                    let _was = members.remove(member);
                }
            }
        }
        members
    }

    /// The members of `node` the act itself moves: each it joins, takes out or begins the node with, and each member it states a fact of.
    fn moving(&self, node: Uuid) -> BTreeSet<Uuid> {
        let stepped = self.steps_at.get(&node).into_iter().flat_map(BTreeMap::keys);
        let begun = self.begun_with.get(&node).into_iter().flatten();
        let edited = self.edited_in.get(&node).into_iter().flatten();
        stepped.chain(begun).chain(edited).copied().collect()
    }

    /// How many members `node`, of the kind named `kind`, holds after the act, of each kind, in each state: the count kept of it, with the
    /// members the act moves counted as the act leaves them.
    ///
    /// # Errors
    /// The refusals of `Standing::members_counted` and of `stands`.
    pub(super) fn heads_of(&self, node: Uuid, kind: &str) -> Result<Headcount, Cause> {
        let moving = self.moving(node);
        let mut heads = if self.begun_with.contains_key(&node) {
            Headcount::none()
        } else {
            self.standing.members_counted(self.judged,node, kind, &moving).map_err(Cause::Kind)?
        };
        for member in moving {
            if self.holds(node, member) {
                let (pin, state) = self.stands(member)?;
                heads.join(pin.name(), &state).map_err(Rule::from).map_err(Cause::Kind)?;
            }
        }
        Ok(heads)
    }

    /// The nodes of the kind named `kind`, not among `touched`, that hold a node of `touched` the act states a fact of: its state is
    /// counted in them.
    pub(super) fn holding_edited(&self, touched: &BTreeSet<Uuid>, kind: &str) -> BTreeSet<Uuid> {
        let edited = touched.iter().filter(|node| self.edits.contains_key(*node));
        edited.flat_map(|node| self.standing.nodes_holding(*node)).filter(|outer| !touched.contains(outer) && self.standing.pin_of(*outer).names(kind)).collect()
    }

    /// Whether the act states or takes back `attribute`, the state of `node`.
    fn restates(&self, node: Uuid, attribute: Uuid) -> bool {
        self.edits.get(&node).into_iter().flatten().any(|edit| edit.attribute() == attribute)
    }

    /// Whether the act joins `member` to `node`, takes it out, or begins the node with it.
    fn steps(&self, node: Uuid, member: Uuid) -> bool {
        self.steps_at.get(&node).is_some_and(|steps| steps.contains_key(&member)) || self.begun_with.get(&node).is_some_and(|begun| begun.contains(&member))
    }

    /// Each member whose state, or whose count of nodes of the kind named `kind`, the act changes: those it moves at a node of `nodes`,
    /// and every member of a node whose state, stated by `attribute`, it changes, since each is then in one node more of the one state
    /// and one fewer of the other.
    pub(super) fn members_changed(&self, nodes: &BTreeSet<Uuid>, kind: &str, attribute: Uuid) -> BTreeSet<Uuid> {
        let mut changed = BTreeSet::new();
        for node in nodes {
            changed.extend(self.moving(*node));
            if self.restates(*node, attribute) {
                changed.extend(self.members_of(*node, kind));
            }
        }
        changed
    }

    /// How many nodes of the kind named `kind` `member` is in after the act, in each state: the count kept of it, with each node of
    /// `states`, by the state it is in after the act, counted anew when the act joins the member to it, takes it out, or changes the
    /// node's own state, stated by `attribute`.
    ///
    /// # Errors
    /// The refusal of `Standing::nodes_counted`; `CountOverflows`, as the kinds pass it up.
    pub(super) fn nodes_of(&self, member: Uuid, kind: &str, states: &BTreeMap<Uuid, String>, attribute: Uuid) -> Result<Headcount, Cause> {
        let anew: BTreeSet<Uuid> = states.keys().copied().filter(|node| self.steps(*node, member) || self.restates(*node, attribute)).collect();
        let mut heads = self.standing.nodes_counted(self.judged,member, kind, &anew).map_err(Cause::Kind)?;
        for (node, state) in states {
            if anew.contains(node) && self.holds(*node, member) {
                heads.join(kind, state).map_err(Rule::from).map_err(Cause::Kind)?;
            }
        }
        Ok(heads)
    }

    /// `node`, of the kind named `kind`, whole after the act, in `state`: its members each with their own state, and a member that is a
    /// node with the members it holds. Read for a nested kind, whose outer node holds two.
    ///
    /// # Errors
    /// The refusals of `stands` and of `ActPlan::member_held`.
    pub(super) fn whole(&self, node: Uuid, kind: &str, state: &str) -> Result<Node, Cause> {
        let mut whole = Node::in_state(state);
        for member in self.members_of(node, kind) {
            let (pin, member_state) = self.stands(member)?;
            whole = ActPlan::member_held(self.kinds(),whole, member, &pin, &member_state, || self.members_of(member, pin.name())).map_err(Cause::Kind)?;
        }
        Ok(whole)
    }

    /// Every member of `node`, of the kind named `kind`, after the act, with its facts: read when a rule of the kind reads them.
    ///
    /// # Errors
    /// The refusals of `stands` and of `facts`.
    pub(super) fn heard(&self, node: Uuid, kind: &str) -> Result<Vec<Heard>, Cause> {
        let mut heard = Vec::new();
        for member in self.members_of(node, kind) {
            let (pin, state) = self.stands(member)?;
            heard.push(Heard { id: member, kind: pin.name().to_owned(), state, facts: ActPlan::listed(&self.facts(member)?) });
        }
        Ok(heard)
    }

    /// The ids of the members after the act of each node of `touched`, and of every other node of the kind named `kind` that holds one of
    /// them, one of those nodes, or a member the act takes out of one: what a pair or a member set the act makes is compared among.
    pub(super) fn sets(&self, touched: &BTreeSet<Uuid>, kind: &str) -> BTreeMap<Uuid, BTreeSet<Uuid>> {
        let mut sets: BTreeMap<Uuid, BTreeSet<Uuid>> = touched.iter().map(|node| (*node, self.members_of(*node, kind))).collect();
        let mut reach: BTreeSet<Uuid> = touched.clone();
        for (node, members) in &sets {
            reach.extend(members.iter().copied());
            reach.extend(self.steps_at.get(node).into_iter().flat_map(BTreeMap::keys).copied());
        }
        for member in reach {
            for node in self.standing.nodes_holding(member) {
                if !sets.contains_key(&node) && self.standing.pin_of(node).names(kind) {
                    let _new = sets.insert(node, self.members_of(node, kind));
                }
            }
        }
        sets
    }
}
