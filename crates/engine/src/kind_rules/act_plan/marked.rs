//! Holds the units of one unique key by the tuple each states.

use base::fact::FactValue;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};
use unit::unique::{UniqueKey, UniqueValue};

/// The units of one declaration by the tuple each states of the facts of one unique key: the key owns the order of its facts and
/// the comparison of each, so two units the check calls one stand under one tuple.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marked {
    key: UniqueKey,
    units: BTreeMap<Vec<UniqueValue>, BTreeSet<Uuid>>,
}

impl Marked {
    /// The units of the key `key`, none yet.
    #[must_use]
    pub const fn by(key: UniqueKey) -> Self {
        Self { key, units: BTreeMap::new() }
    }

    /// The key the units are held by.
    #[must_use]
    pub const fn key(&self) -> &UniqueKey {
        &self.key
    }

    /// Whether the units are keyed by `key`: a key asked for under another key is not answered by these tuples.
    #[must_use]
    pub fn is_by(&self, key: &UniqueKey) -> bool {
        self.key == *key
    }

    /// `unit` states the tuple of `facts` under these keys, when it holds every fact of the key.
    pub fn states(&mut self, unit: Uuid, facts: &BTreeMap<Uuid, FactValue>) {
        if let Some(tuple) = self.key.tuple(facts) {
            self.states_tuple(unit, &tuple);
        }
    }

    /// `unit` states `tuple`.
    pub fn states_tuple(&mut self, unit: Uuid, tuple: &[UniqueValue]) {
        match self.units.entry(tuple.to_vec()) {
            std::collections::btree_map::Entry::Occupied(mut held) => {
                let _new = held.get_mut().insert(unit);
            }
            std::collections::btree_map::Entry::Vacant(first) => {
                let _set = first.insert(BTreeSet::from([unit]));
            }
        }
    }

    /// `unit` states no more the tuple of `facts` under these keys.
    pub fn leaves(&mut self, unit: Uuid, facts: &BTreeMap<Uuid, FactValue>) {
        if let Some(tuple) = self.key.tuple(facts) {
            self.leaves_tuple(unit, &tuple);
        }
    }

    /// `unit` states `tuple` no more. The tuple goes with its last unit, so units kept act by act and units read again from the
    /// record are one value.
    pub fn leaves_tuple(&mut self, unit: Uuid, tuple: &[UniqueValue]) {
        if let std::collections::btree_map::Entry::Occupied(mut held) = self.units.entry(tuple.to_vec()) {
            let _was = held.get_mut().remove(&unit);
            if held.get().is_empty() {
                let _emptied = held.remove();
            }
        }
    }

    /// The units that state `tuple`, in the order of their ids.
    pub fn stating_tuple(&self, tuple: &[UniqueValue]) -> impl Iterator<Item = Uuid> + '_ {
        self.units.get(tuple).into_iter().flatten().copied()
    }

    /// The units that state a tuple the key's comparison calls one with `facts`, in the order of their ids.
    pub fn stating(&self, facts: &BTreeMap<Uuid, FactValue>) -> impl Iterator<Item = Uuid> + '_ {
        let mut found = Vec::new();
        if let Some(tuple) = self.key.tuple(facts) {
            for unit in self.stating_tuple(&tuple) {
                found.push(unit);
            }
        }
        found.into_iter()
    }
}
