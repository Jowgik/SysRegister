//! A command's changes grouped by what they name.

use crate::command::{Changed, Changing, FactAsk};
use base::id::Uuid;
use std::collections::BTreeMap;

/// One unit's or one node's facts, asked together across a command's changes: a unit or a node named twice is one change.
#[derive(Debug)]
pub struct Group {
    pub(super) id: Uuid,
    pub(super) facts: Vec<FactAsk>,
}

impl Group {
    fn begin(id: Uuid, change: &Changing) -> Self {
        Self { id, facts: change.facts().to_vec() }
    }

    fn absorb(&mut self, change: &Changing) {
        self.facts.extend(change.facts().iter().cloned());
    }

    /// The changes of a command that name a unit, grouped by unit.
    pub(super) fn units(changes: &[Changing]) -> Vec<Self> {
        Self::of(changes.iter().filter_map(|change| match change.changed() {
            Changed::Unit(unit) => Some((unit, change)),
            Changed::Node(_node) => None,
        }))
    }

    /// The changes of a command that name a structural node, grouped by node (Decided 2026-11-14b, C).
    pub(super) fn nodes(changes: &[Changing]) -> Vec<Self> {
        Self::of(changes.iter().filter_map(|change| match change.changed() {
            Changed::Unit(_unit) => None,
            Changed::Node(node) => Some((node, change)),
        }))
    }

    /// Changes grouped by what they name, in the order each is first named: each is found by its key, so a command of N
    /// units costs N lookups, not N scans.
    fn of<'c>(changes: impl Iterator<Item = (Uuid, &'c Changing)>) -> Vec<Self> {
        let mut found: BTreeMap<Uuid, (usize, Self)> = BTreeMap::new();
        for (id, change) in changes {
            let next = found.len();
            let _kept = found.entry(id).and_modify(|(_named, group)| group.absorb(change)).or_insert_with(|| (next, Self::begin(id, change)));
        }
        let mut ordered: Vec<(usize, Self)> = found.into_values().collect();
        ordered.sort_by_key(|(named, _group)| *named);
        ordered.into_iter().map(|(_named, group)| group).collect()
    }
}
