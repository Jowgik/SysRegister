//! Keeps each index of memory with the rows it is read from.

use super::whole::Memory;
use base::id::Uuid;
use base::mark::Read;
use record::fact::FactRow;
use record::start::Start;
use std::collections::{BTreeMap, BTreeSet};

impl Memory {
    /// `start` held, its unit among the units of the kind it pins and the unique marks of its declaration held: the one door of
    /// `starts` and `kind_units`.
    pub(super) fn keep_start(&mut self, start: Start<Read>) {
        Self::filed(&mut self.kind_units, start.under().name().to_owned(), start.unit());
        self.mark_start(&start);
        let _first = self.starts.insert(start.unit(), start);
    }

    /// `row` held as its unit's last fact of its attribute, and its unit under the value it now states when its declaration marks the
    /// attribute unique: the one door of `facts` and `stating`.
    pub(super) fn keep_fact(&mut self, row: FactRow<Read>) {
        Self::filed(&mut self.stating, row.attribute(), row.unit());
        self.mark_fact(&row);
        let _earlier = self.facts.insert((row.unit(), row.attribute()), row);
    }

    /// `header` held, and its node among the nodes of the kind it pins: the one door of `node_headers` and `kind_nodes`.
    pub(super) fn keep_header(&mut self, header: node::Header<Read>) {
        Self::filed(&mut self.kind_nodes, header.under().name().to_owned(), header.id());
        let _first = self.node_headers.insert(header.id(), header);
    }

    /// `id` filed under `key` in `index`: the first id under a key makes its set.
    fn filed<K: Ord>(index: &mut BTreeMap<K, BTreeSet<Uuid>>, key: K, id: Uuid) {
        match index.entry(key) {
            std::collections::btree_map::Entry::Occupied(mut held) => {
                let _new = held.get_mut().insert(id);
            }
            std::collections::btree_map::Entry::Vacant(first) => {
                let _set = first.insert(BTreeSet::from([id]));
            }
        }
    }
}
