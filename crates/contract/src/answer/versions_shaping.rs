//! Shapes a unit's versions from its rows.

use crate::answer::versions::{VersionAnswer, VersionFactAnswer, VersionsAnswer};
use crate::names::name_of;
use crate::refusal::Refusal;
use crate::wire::base64;
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read as Marked;
use engine::opening::Revealed;
use record::fact::FactRow;
use record::start::Start;
use record::state::VersionRow;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

impl VersionFactAnswer {
    /// The fact row `row`, with the name `labels` give its attribute when they are asked, and its value opened when `revealed`
    /// holds it (the service role), the row's own value otherwise.
    fn of(row: &FactRow<Marked>, labels: Option<&BTreeMap<Uuid, String>>, revealed: &Revealed) -> Self {
        let name = match labels {
            Some(held) => name_of(held, row.attribute()).map(String::from),
            None => None,
        };
        let shown = match revealed.value(row.tx(), row.attribute()) {
            Some(opened) => opened,
            None => row.value(),
        };
        Self::showing(row, name, shown)
    }

    /// The fact row `row` named by `labels`, its value as its row holds it: what a graph read shows.
    pub(crate) fn stored(row: &FactRow<Marked>, labels: &BTreeMap<Uuid, String>) -> Self {
        Self::showing(row, name_of(labels, row.attribute()).map(String::from), row.value())
    }

    /// The fact row `row` under `name`, its value shown as `value`: the one shaping of a fact row of a unit's version.
    fn showing(row: &FactRow<Marked>, name: Option<String>, value: &FactValue) -> Self {
        Self { attribute: row.attribute().to_string(), name, value_type: value.fact_type().number(), value: base64(&value.encode()), stance: row.stance().number(), line: row.line() }
    }
}

impl VersionsAnswer {
    /// The versions `versions` of the unit `start` started, each with the facts of `facts` its transaction stated, in the version's order
    /// and each fact in its line's. A version no fact row names states none (a move of value makes a version with no fact).
    ///
    /// # Errors
    /// `FactOutsideVersion` for a fact row whose transaction made none of the versions.
    pub fn of(start: &Start<Marked>, versions: &[VersionRow<Marked>], facts: &[FactRow<Marked>]) -> Result<Self, Refusal> {
        Self::shown(start, versions, facts, None, &Revealed::nothing(start.wall()))
    }

    /// The versions as `of` shows them, each fact with the name `labels` give its attribute (none for a fact they do not name), and
    /// each sensitive value `revealed` shown as the opened value, never the sealed bytes its row holds: what the service role is
    /// given (`Walls::reader`); every other reader is given `Revealed::nothing`.
    ///
    /// # Errors
    /// As `of`.
    pub fn opened(start: &Start<Marked>, versions: &[VersionRow<Marked>], facts: &[FactRow<Marked>], labels: &BTreeMap<Uuid, String>, revealed: &Revealed) -> Result<Self, Refusal> {
        Self::shown(start, versions, facts, Some(labels), revealed)
    }

    fn shown(start: &Start<Marked>, versions: &[VersionRow<Marked>], facts: &[FactRow<Marked>], labels: Option<&BTreeMap<Uuid, String>>, revealed: &Revealed) -> Result<Self, Refusal> {
        let mut by_transaction: BTreeMap<Uuid, Vec<&FactRow<Marked>>> = BTreeMap::new();
        for fact in facts {
            match by_transaction.entry(fact.tx()) {
                Entry::Vacant(vacant) => {
                    let _inserted = vacant.insert(vec![fact]);
                }
                Entry::Occupied(mut held) => held.get_mut().push(fact),
            }
        }
        let mut ordered: Vec<&VersionRow<Marked>> = versions.iter().collect();
        ordered.sort_by_key(|row| row.version());
        let mut shown = Vec::with_capacity(ordered.len());
        for row in ordered {
            let mut stated: Vec<&FactRow<Marked>> = Vec::new();
            if let Some(rows) = by_transaction.remove(&row.tx()) {
                stated = rows;
            }
            stated.sort_by_key(|fact| fact.line());
            shown.push(VersionAnswer { version: row.version(), transaction: row.tx().to_string(), time: row.time(), facts: stated.into_iter().map(|fact| VersionFactAnswer::of(fact, labels, revealed)).collect() });
        }
        if !by_transaction.is_empty() {
            return Err(Refusal::FactOutsideVersion);
        }
        Ok(Self { unit: start.unit().to_string(), kind: String::from(start.under().name()), kind_version: start.under().version(), versions: shown })
    }
}
