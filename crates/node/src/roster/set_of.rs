//! The set under one key of an index.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

/// The set under `key`, an empty one made when the key holds none: one of the two indexes of a roster, the node's members
/// and the member's nodes, each held as a map of sets.
pub(super) fn set_of<K: Ord, V: Ord>(map: &mut BTreeMap<K, BTreeSet<V>>, key: K) -> &mut BTreeSet<V> {
    match map.entry(key) {
        Entry::Occupied(found) => found.into_mut(),
        Entry::Vacant(slot) => slot.insert(BTreeSet::new()),
    }
}
