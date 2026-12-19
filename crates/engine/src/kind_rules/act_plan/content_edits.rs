//! Reads what the act asks of the facts of each unit or node from its content.

use crate::command::{Changed, Content};
use crate::kind_rules::act_plan::edit::Edit;
use crate::kind_rules::act_plan::parts::ActPlan;
use base::id::Uuid;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

impl ActPlan {
    /// What the act asks of the facts of each unit and node, keyed by its id, read once from the content: the facts each start
    /// states, then each change, then the facts of each node it begins, in the order asked.
    pub(super) fn edits_of(content: &Content) -> BTreeMap<Uuid, Vec<Edit>> {
        let mut edits: BTreeMap<Uuid, Vec<Edit>> = BTreeMap::new();
        for starting in content.starts() {
            let group = match edits.entry(starting.unit()) {
                Entry::Occupied(held) => held.into_mut(),
                Entry::Vacant(first) => first.insert(Vec::new()),
            };
            group.extend(starting.facts().iter().map(Edit::of));
        }
        for change in content.changes() {
            let id = match change.changed() {
                Changed::Unit(unit) | Changed::Node(unit) => unit,
            };
            let group = match edits.entry(id) {
                Entry::Occupied(held) => held.into_mut(),
                Entry::Vacant(first) => first.insert(Vec::new()),
            };
            group.extend(change.facts().iter().map(Edit::of));
        }
        for begun in content.links().begun() {
            let group = match edits.entry(begun.id()) {
                Entry::Occupied(held) => held.into_mut(),
                Entry::Vacant(first) => first.insert(Vec::new()),
            };
            group.extend(begun.facts().iter().map(|ask| {
                let fact = ask.fact();
                Edit::Assert(fact.attribute(), fact.value().clone())
            }));
        }
        edits
    }
}
