//! The fact columns of a kind's tables.

use super::column::Column;
use super::kind_rows::KindRows;
use base::id::Uuid;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry as MapEntry;

impl KindRows {
    /// Each fact column of the kind's tables, by its attribute, with what it holds.
    pub(super) fn columns(&self) -> BTreeMap<Uuid, Column> {
        let mut columns: BTreeMap<Uuid, Column> = BTreeMap::new();
        for chain in &self.chains {
            for stood in &chain.versions {
                for (attribute, value) in &stood.facts {
                    let typed = value.fact_type();
                    match columns.entry(*attribute) {
                        MapEntry::Vacant(vacant) => {
                            let _inserted = vacant.insert(Column::Typed(typed));
                        }
                        MapEntry::Occupied(mut held) => {
                            if *held.get() != Column::Typed(typed) {
                                let _before = held.insert(Column::Encoded);
                            }
                        }
                    }
                }
            }
        }
        columns
    }
}
