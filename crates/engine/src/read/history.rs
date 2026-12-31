//! Verifies a wall's unit history against the kind versions it was judged under.

use super::Read;
use crate::kind_rules::act_plan::modding;
use crate::kind_rules::carried::Carried;
use crate::kind_rules::kinds::{Held, HeldKind, HeldState, StateOf};
use crate::refusal::Refusal;
use crate::walls::door::Walls;
use crate::writer::Writer;
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read as Marked;
use record::fact::FactRow;
use record::start::Start;
use record::state::VersionRow;
use std::collections::{BTreeMap, BTreeSet};

/// Why a unit's stored history is refused: a state transition the kind version it was judged under does not name, or one a later
/// version reopened after an earlier version marked the state final.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum HistoryBreakCase {
    /// The transition is not one the kind version the unit was judged under names.
    Absent,
    /// The state was marked final in an earlier version and a later version added a step out of it.
    Reopened,
}

/// One state transition in a unit's history that its kind version does not admit, or admits only after a later version reopened a
/// final state.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct HistoryBreak {
    unit: Uuid,
    version: i64,
    kind: String,
    kind_version: i64,
    from: String,
    to: String,
    case: HistoryBreakCase,
}

impl HistoryBreak {
    /// The unit whose history holds the transition.
    #[must_use]
    pub const fn unit(&self) -> Uuid {
        self.unit
    }

    /// The unit's version that took the transition.
    #[must_use]
    pub const fn version(&self) -> i64 {
        self.version
    }

    /// The kind of the unit.
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The kind version the unit was judged under.
    #[must_use]
    pub const fn kind_version(&self) -> i64 {
        self.kind_version
    }

    /// The state the unit left.
    #[must_use]
    pub fn from(&self) -> &str {
        &self.from
    }

    /// The state the unit reached.
    #[must_use]
    pub fn to(&self) -> &str {
        &self.to
    }

    /// Why the transition is refused.
    #[must_use]
    pub fn case(&self) -> HistoryBreakCase {
        self.case.clone()
    }
}

impl Walls {
    /// Verify the history of every unit of the wall `by` serves: each state transition a unit's versions record is held to a step the
    /// kind version the unit was judged under names, and to no step reopened after an earlier version marked that state final. The
    /// breaks are ordered by unit, version, kind, from and to; an empty list is a clean history.
    ///
    /// # Errors
    /// The database's refusal, the row's refusal, or the refusal of a stored kind version carried by an action of the wall.
    pub async fn verify_history(&self, by: &Writer) -> Result<Vec<HistoryBreak>, Refusal> {
        let wall = by.wall();
        let starts: Vec<Start<Marked>> = self.select(by, &Read::<Start<Marked>>::of()?).await?;
        let versions: Vec<VersionRow<Marked>> = self.select(by, &Read::<VersionRow<Marked>>::of()?).await?;
        let facts: Vec<FactRow<Marked>> = self.select(by, &Read::<FactRow<Marked>>::of()?).await?;
        let action_facts: Vec<action::fact::Row<'static, Marked>> = self.select(by, &Read::<action::fact::Row<'static, Marked>>::of()?).await?;
        let declarations = Carried::versions(wall, &action_facts).map_err(Refusal::from)?;
        let mut held_by: BTreeMap<(String, i64), Held> = BTreeMap::new();
        let mut of_kind: BTreeMap<String, BTreeMap<i64, Held>> = BTreeMap::new();
        for declaration in declarations {
            let (name, version) = (declaration.name().to_owned(), declaration.version());
            let held = declaration.held().clone();
            let _before = held_by.insert((name.clone(), version), held.clone());
            let _before = of_kind.entry(name).or_default().insert(version, held);
        }
        let mut reopened: BTreeSet<(String, String)> = BTreeSet::new();
        for (name, versions_of_kind) in &of_kind {
            let mut closed: BTreeSet<String> = BTreeSet::new();
            for held in versions_of_kind.values() {
                for state in &closed {
                    if held.has_outgoing(state) {
                        let _new = reopened.insert((name.clone(), state.clone()));
                    }
                }
                closed.extend(held.final_states());
            }
        }
        let mut versions_of: BTreeMap<Uuid, Vec<&VersionRow<Marked>>> = BTreeMap::new();
        for row in &versions {
            match versions_of.entry(row.unit()) {
                std::collections::btree_map::Entry::Occupied(mut held) => held.get_mut().push(row),
                std::collections::btree_map::Entry::Vacant(first) => {
                    let _rows = first.insert(vec![row]);
                }
            }
        }
        for rows in versions_of.values_mut() {
            rows.sort_by_key(|row| row.version());
        }
        let mut facts_of: BTreeMap<(Uuid, Uuid), Vec<&FactRow<Marked>>> = BTreeMap::new();
        for row in &facts {
            match facts_of.entry((row.tx(), row.unit())) {
                std::collections::btree_map::Entry::Occupied(mut held) => held.get_mut().push(row),
                std::collections::btree_map::Entry::Vacant(first) => {
                    let _rows = first.insert(vec![row]);
                }
            }
        }
        for rows in facts_of.values_mut() {
            rows.sort_by_key(|row| row.line());
        }
        let mut found = Vec::new();
        for start in &starts {
            let (name, kind_version) = (start.under().name(), start.under().version());
            let Some(held) = held_by.get(&(name.to_owned(), kind_version)) else { continue };
            let resolved = modding(start.under(), held).map_err(Refusal::from)?;
            let held = resolved.as_ref();
            let StateOf::By(state_attribute) = held.state() else { continue };
            let Some(rows) = versions_of.get(&start.unit()) else { continue };
            let mut previous: Option<String> = None;
            for row in rows {
                let mut current = previous.clone();
                if let Some(changed) = facts_of.get(&(row.tx(), row.unit())) {
                    for fact in changed {
                        if fact.attribute() != state_attribute {
                            continue;
                        }
                        match fact.stance() {
                            record::fact::Stance::Assert => {
                                if let FactValue::Text { 0: text, .. } = fact.value() {
                                    current = Some(text.clone());
                                }
                            }
                            record::fact::Stance::Retract => {
                                current = None;
                            }
                        }
                    }
                }
                if let (Some(from), Some(to)) = (&previous, &current)
                    && from != to
                {
                    let reopened_here = reopened.contains(&(name.to_owned(), from.clone()));
                    if reopened_here || held.step(from, to).is_err() {
                        let case = if reopened_here { HistoryBreakCase::Reopened } else { HistoryBreakCase::Absent };
                        found.push(HistoryBreak { unit: start.unit(), version: row.version(), kind: name.to_owned(), kind_version, from: from.clone(), to: to.clone(), case });
                    }
                }
                previous = current;
            }
        }
        found.sort();
        Ok(found)
    }

    /// As `verify_history`: the state transitions of the wall `by` serves that its kind versions do not admit.
    ///
    /// # Errors
    /// As `verify_history`.
    pub async fn history_breaks(&self, by: &Writer) -> Result<Vec<HistoryBreak>, Refusal> {
        self.verify_history(by).await
    }
}
