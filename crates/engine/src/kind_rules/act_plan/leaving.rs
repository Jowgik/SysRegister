//! Answers for the wall as the act's own data step leaves it.

use crate::command::{Changed, Changing};
use crate::kind_rules::act_plan::asserted_by::AssertedBy;
use crate::kind_rules::act_plan::blocks::Blocks;
use crate::kind_rules::act_plan::edit::Edit;
use crate::kind_rules::act_plan::in_measure::InMeasure;
use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::pinning::Pinning;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::act_plan::stated::Stated;
use crate::kind_rules::act_plan::unopened::Unopened;
use crate::kind_rules::kinds::JudgedUnder;
use crate::kind_rules::refusal::Rule;
use base::fact::{Fact, FactValue};
use base::id::Uuid;
use operators::rule::Headcount;
use std::collections::{BTreeMap, BTreeSet};

/// The wall as the act's own data step leaves it (founder, 2026-11-27: a move may carry acts that bring the breaking units to the new
/// version, "judged and written together with the move as one whole act"): what `under` holds, with the facts the act's changes state or
/// take back applied in the order asked. A move is judged against it, so a unit the data step brings to the version does not block the
/// move, and one it leaves or puts out of the version does. An act with no change leaves the wall as `under` holds it.
#[derive(Debug)]
pub struct Leaving<'a, S> {
    under: &'a S,
    edits: BTreeMap<Uuid, Vec<Edit>>,
}

impl<'a, S: Standing> Leaving<'a, S> {
    /// The wall `under` as the facts of `changes` leave it.
    #[must_use]
    pub fn by(under: &'a S, changes: &[Changing]) -> Self {
        let mut edits: BTreeMap<Uuid, Vec<Edit>> = BTreeMap::new();
        for change in changes {
            let (Changed::Unit(id) | Changed::Node(id)) = change.changed();
            let asked = change.facts().iter().map(Edit::of);
            match edits.entry(id) {
                std::collections::btree_map::Entry::Occupied(mut earlier) => earlier.get_mut().extend(asked),
                std::collections::btree_map::Entry::Vacant(first) => {
                    let _new = first.insert(asked.collect());
                }
            }
        }
        Self { under, edits }
    }

    /// The facts `held`, those `unit` holds, as the act's changes of it leave them.
    fn laid(&self, unit: Uuid, held: Vec<Fact>) -> Vec<Fact> {
        let mut held: BTreeMap<Uuid, FactValue> = held.into_iter().map(|fact| (fact.attribute(), fact.value().clone())).collect();
        for edit in self.edits.get(&unit).into_iter().flatten() {
            match edit {
                Edit::Assert(attribute, value) => {
                    let _before = held.insert(*attribute, value.clone());
                }
                Edit::Retract(attribute) => {
                    let _was = held.remove(attribute);
                }
            }
        }
        held.into_iter().map(|(attribute, value)| Fact::of(attribute, value)).collect()
    }
}

impl<S: Standing> Standing for Leaving<'_, S> {
    fn fact(&self, unit: Uuid, attribute: Uuid) -> Stated {
        match self.edits.get(&unit).and_then(|edits| edits.iter().rfind(|edit| edit.attribute() == attribute)) {
            Some(Edit::Assert(_attribute, value)) => Stated::Holds(value.clone()),
            Some(Edit::Retract(_attribute)) => Stated::TakenBack,
            None => self.under.fact(unit, attribute),
        }
    }

    fn facts_of(&self, unit: Uuid) -> Vec<Fact> {
        self.laid(unit, self.under.facts_of(unit))
    }

    fn opened_facts_of(&self, unit: Uuid) -> Result<Vec<Fact>, Unopened> {
        Ok(self.laid(unit, self.under.opened_facts_of(unit)?))
    }

    fn pin_of(&self, unit: Uuid) -> Pinning {
        self.under.pin_of(unit)
    }

    fn nodes_pinned(&self, kind: &str) -> BTreeMap<Uuid, BTreeSet<Uuid>> {
        self.under.nodes_pinned(kind)
    }

    fn members_of(&self, node: Uuid, kind: &str) -> BTreeSet<Uuid> {
        self.under.members_of(node, kind)
    }

    fn units_pinned(&self, kind: &str) -> Vec<Uuid> {
        self.under.units_pinned(kind)
    }

    fn nodes_holding(&self, unit: Uuid) -> BTreeSet<Uuid> {
        self.under.nodes_holding(unit)
    }

    fn is_member(&self, node: Uuid, member: Uuid) -> bool {
        self.under.is_member(node, member)
    }

    /// What `under` counts, with each member the act's changes name counted as they leave it.
    fn members_counted(&self, judged: &JudgedUnder<'_>,node: Uuid, kind: &str, without: &BTreeSet<Uuid>) -> Result<Headcount, Rule> {
        let changed: BTreeSet<Uuid> = self.edits.keys().copied().filter(|id| self.under.is_member(node, *id)).collect();
        let apart: BTreeSet<Uuid> = without.union(&changed).copied().collect();
        let mut heads = self.under.members_counted(judged,node, kind, &apart)?;
        for id in changed.difference(without) {
            let (named, state) = ActPlan::stands(self, judged.kinds(), *id)?;
            heads.join(&named, &state)?;
        }
        Ok(heads)
    }

    /// What `under` counts, with each node the act's changes name counted as they leave it.
    fn nodes_counted(&self, judged: &JudgedUnder<'_>,member: Uuid, kind: &str, without: &BTreeSet<Uuid>) -> Result<Headcount, Rule> {
        let changed: BTreeSet<Uuid> = self.edits.keys().copied().filter(|id| self.under.is_member(*id, member) && self.under.pin_of(*id).names(kind)).collect();
        let apart: BTreeSet<Uuid> = without.union(&changed).copied().collect();
        let mut heads = self.under.nodes_counted(judged,member, kind, &apart)?;
        for id in changed.difference(without) {
            let (named, state) = ActPlan::stands(self, judged.kinds(), *id)?;
            heads.join(&named, &state)?;
        }
        Ok(heads)
    }

    fn agent_of(&self, unit: Uuid, attribute: Uuid) -> AssertedBy {
        self.under.agent_of(unit, attribute)
    }

    fn holding_of(&self, unit: Uuid, measure: Uuid) -> InMeasure {
        self.under.holding_of(unit, measure)
    }

    fn blocks_containing(&self, unit: Uuid) -> Blocks {
        self.under.blocks_containing(unit)
    }
}
