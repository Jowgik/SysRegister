//! Holds the units of each unique key by the tuple they state.

use super::whole::Memory;
use crate::kind_rules::act_plan::{Declarer, Indexed, Marked, modding};
use crate::kind_rules::kinds::{HeldFacts, WallKinds};
use crate::kind_rules::refusal::Rule as KindRule;
use crate::refusal::Refusal;
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read;
use record::fact::{FactRow, Stance};
use record::start::{Start, Under};
use std::collections::BTreeMap;
use unit::unique::UniqueKey;

impl Memory {
    /// The keys of the declaration `start`'s unit is held to, held from the declaration's first unit on (`keep_start`).
    pub(super) fn mark_start(&mut self, start: &Start<Read>) {
        Self::started(&mut self.unique, &self.kinds, start.under());
    }

    /// `row`, the last fact of its attribute of its unit from now on, held by the tuple of each key its declaration marks unique
    /// (`keep_fact`, before it holds the row). A key the unit held whole before the row leaves its old tuple and takes the new one,
    /// when it still holds every fact of the key; a fact taken back leaves the key's tuple. A unit the wall holds no start of is
    /// under no declaration.
    pub(super) fn mark_fact(&mut self, row: &FactRow<Read>) {
        let Some(start) = self.starts.get(&row.unit()) else { return };
        let declarer = Declarer::of(start.under());
        Self::stated(&mut self.unique, &self.facts, &declarer, row);
    }

    /// The units of each unique key held again, whole, from the starts, the last facts and the kinds in force (`keep_kinds`): a
    /// version may mark new facts unique, or compare a key otherwise.
    pub(super) fn mark_again(&mut self) {
        self.unique = BTreeMap::new();
        for start in self.starts.values() {
            Self::started(&mut self.unique, &self.kinds, start.under());
        }
        let mut stated: BTreeMap<Uuid, BTreeMap<Uuid, FactValue>> = BTreeMap::new();
        for ((unit, attribute), row) in &self.facts {
            if matches!(row.stance(), Stance::Assert) {
                match stated.entry(*unit) {
                    std::collections::btree_map::Entry::Occupied(mut held) => {
                        let _was = held.get_mut().insert(*attribute, row.value().clone());
                    }
                    std::collections::btree_map::Entry::Vacant(first) => {
                        let _facts = first.insert(BTreeMap::from([(*attribute, row.value().clone())]));
                    }
                }
            }
        }
        for (unit, start) in &self.starts {
            let Some(facts) = stated.get(unit) else { continue };
            let declarer = Declarer::of(start.under());
            if let Some(marks) = self.unique.get_mut(&declarer) {
                for marked in marks.values_mut() {
                    marked.states(*unit, facts);
                }
            }
        }
    }

    /// The units of the key `key` the declaration `declarer` holds, by the tuple they state, when the declaration holds it.
    pub(super) fn marked(&self, declarer: &Declarer, key: &UniqueKey) -> Indexed<'_> {
        match self.unique.get(declarer).and_then(|keys| keys.get(key)) {
            Some(marked) if marked.is_by(key) => Indexed::ByValue(marked),
            Some(_) | None => Indexed::EveryUnit,
        }
    }

    /// The unit of `kind` holding `value` as `attribute`, when the kind declares a single-fact unique key on it: one keyed
    /// read of the writer's unique-mark index, never a scan of the kind's units, and the same comparison the writer checks by.
    ///
    /// # Errors
    /// `UnitOfNoKindInForce` for a kind the wall does not hold; `AttributeNotInKind` for a fact the kind does not mark unique;
    /// `FactValueRepeated` for a unique mark that holds more than one unit.
    pub fn unique_unit(&self, kind: &str, attribute: Uuid, value: &FactValue) -> Result<Option<Uuid>, Refusal> {
        let Some(held) = self.kinds.in_force(kind) else { return Err(Refusal::Kind(KindRule::UnitOfNoKindInForce)) };
        let Some(comparison) = held.unique_comparison(attribute) else {
            return Err(Refusal::Kind(KindRule::Unit(unit::refusal::Refusal::AttributeNotInKind)));
        };
        let key = UniqueKey::single(attribute, comparison);
        let declarer = Declarer::Kind(kind.to_owned());
        let Some(marked) = self.unique.get(&declarer).and_then(|marks| marks.get(&key)) else { return Ok(None) };
        if !marked.is_by(&key) {
            return Err(Refusal::Kind(KindRule::Unit(unit::refusal::Refusal::AttributeNotInKind)));
        }
        let mut facts = BTreeMap::new();
        let _one = facts.insert(attribute, value.clone());
        let mut found = marked.stating(&facts);
        let first = found.next();
        if found.next().is_some() {
            return Err(Refusal::Kind(KindRule::Unit(unit::refusal::Refusal::FactValueRepeated)));
        }
        Ok(first)
    }

    /// The keys of the declaration of a unit started under `under`, held in `unique` with no unit, once. A kind no version of which is
    /// in force, or a mod that does not read under it, marks nothing that can be read: the declaration stays not held, so it is
    /// answered `Indexed::EveryUnit`, and is read again when the kinds in force change.
    fn started(unique: &mut BTreeMap<Declarer, BTreeMap<UniqueKey, Marked>>, kinds: &WallKinds, under: &Under) {
        let declarer = Declarer::of(under);
        if unique.contains_key(&declarer) {
            return;
        }
        let Some(in_force) = kinds.in_force(under.name()) else { return };
        match modding(under, in_force) {
            Ok(held) => {
                let mut marks: BTreeMap<UniqueKey, Marked> = BTreeMap::new();
                for key in held.unique_keys() {
                    let _first = marks.insert(key.clone(), Marked::by(key.clone()));
                }
                let _first = unique.insert(declarer, marks);
            }
            // The refusal is given where an act names the unit: its plan reads the same pin (`WallKinds::resolved`) and is refused with it.
            // This index only answers `Indexed::EveryUnit` for it, and is kept after a commit, where no act is left to refuse.
            Err(_unread) => {}
        }
    }

    /// `row` in `unique` as the last fact of its attribute of a unit under `declarer`, after `rows`: each key that names the
    /// attribute leaves the tuple the unit held before the row and states the tuple it holds after it. A key the unit held whole
    /// before and not after loses its unit; one it holds whole after and not before gains it; a value taken back frees its tuple.
    fn stated(unique: &mut BTreeMap<Declarer, BTreeMap<UniqueKey, Marked>>, rows: &BTreeMap<(Uuid, Uuid), FactRow<Read>>, declarer: &Declarer, row: &FactRow<Read>) {
        let Some(marks) = unique.get_mut(declarer) else { return };
        for marked in marks.values_mut() {
            if !marked.key().contains(row.attribute()) {
                continue;
            }
            let key = marked.key().clone();
            let before = Self::facts_for(&key, rows, row.unit(), None);
            let after = Self::facts_for(&key, rows, row.unit(), Some(row));
            if let Some(tuple) = key.tuple(&before) {
                marked.leaves_tuple(row.unit(), &tuple);
            }
            if let Some(tuple) = key.tuple(&after) {
                marked.states_tuple(row.unit(), &tuple);
            }
        }
    }

    /// The values the unit states for the facts of `key` in `rows`, with `update` standing for the one row about to be held when
    /// it is some. A fact retracted states none.
    fn facts_for(key: &UniqueKey, rows: &BTreeMap<(Uuid, Uuid), FactRow<Read>>, unit: Uuid, update: Option<&FactRow<Read>>) -> BTreeMap<Uuid, FactValue> {
        let mut facts: BTreeMap<Uuid, FactValue> = BTreeMap::new();
        for attribute in key.attributes() {
            let mut stated = rows.get(&(unit, attribute));
            if let Some(row) = update
                && row.attribute() == attribute
            {
                stated = Some(row);
            }
            if let Some(row) = stated
                && matches!(row.stance(), Stance::Assert)
            {
                let _first = facts.insert(attribute, row.value().clone());
            }
        }
        facts
    }
}
