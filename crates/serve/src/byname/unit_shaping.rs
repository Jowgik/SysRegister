//! Shapes what a unit states under the names it was asked by.

use super::unit_bodies::{NamedFactAnswer, NamedVersionAnswer, NamedVersionFactAnswer};
use base::mark::Read as Marked;
use contract::answer::{VersionAnswer, VersionFactAnswer};
use contract::wire::base64;
use record::fact::FactRow;
use std::collections::BTreeMap;

impl NamedFactAnswer {
    /// The fact asked as `name`: what the row `stated` holds, or that the unit does not state it now.
    pub(super) fn of(name: &str, stated: Option<&FactRow<Marked>>) -> Self {
        match stated {
            Some(row) => Self { name: String::from(name), stated: true, value_type: row.value().fact_type().number(), value: base64(&row.value().encode()), transaction: row.tx().to_string() },
            None => Self { name: String::from(name), stated: false, value_type: 0, value: String::new(), transaction: String::new() },
        }
    }
}

impl NamedVersionFactAnswer {
    /// The fact `fact` of a version, under the name `name` it was asked as.
    fn of(name: &str, fact: &VersionFactAnswer) -> Self {
        Self { name: String::from(name), value_type: fact.value_type, value: fact.value.clone(), stance: fact.stance, line: fact.line }
    }
}

impl NamedVersionAnswer {
    /// The version `version` with those of its facts that `names` holds, each by its attribute's text.
    pub(super) fn of(version: &VersionAnswer, names: &BTreeMap<String, &str>) -> Self {
        let facts = version.facts.iter().filter_map(|fact| names.get(&fact.attribute).map(|name| NamedVersionFactAnswer::of(name, fact))).collect();
        Self { version: version.version, transaction: version.transaction.clone(), time: version.time, facts }
    }
}
