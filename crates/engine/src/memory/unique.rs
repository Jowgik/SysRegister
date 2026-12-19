//! Holds the units of each unique mark by value.

use super::whole::Memory;
use crate::kind_rules::act_plan::{Declarer, Indexed, Marked, modding};
use crate::kind_rules::kinds::{HeldFacts, WallKinds};
use base::id::Uuid;
use base::mark::Read;
use record::fact::{FactRow, Stance};
use record::start::{Start, Under};
use std::collections::BTreeMap;
use unit::unique::Comparison;

impl Memory {
    /// The marks of the declaration `start`'s unit is held to, held from the declaration's first unit on (`keep_start`).
    pub(super) fn mark_start(&mut self, start: &Start<Read>) {
        Self::started(&mut self.unique, &self.kinds, start.under());
    }

    /// `row`, the last fact of its attribute of its unit from now on, held by its value when the unit's declaration marks the
    /// attribute unique (`keep_fact`, before it holds the row). A unit the wall holds no start of is under no declaration.
    pub(super) fn mark_fact(&mut self, row: &FactRow<Read>) {
        if let Some(start) = self.starts.get(&row.unit()) {
            let earlier = self.facts.get(&(row.unit(), row.attribute()));
            Self::stated(&mut self.unique, start.under(), earlier, row);
        }
    }

    /// The units of each unique mark held again, whole, from the starts, the last facts and the kinds in force (`keep_kinds`): a
    /// version may mark an attribute its kind did not mark, or compare it otherwise.
    pub(super) fn mark_again(&mut self) {
        self.unique = BTreeMap::new();
        for start in self.starts.values() {
            Self::started(&mut self.unique, &self.kinds, start.under());
        }
        for ((unit, _attribute), row) in &self.facts {
            if let Some(start) = self.starts.get(unit) {
                Self::stated(&mut self.unique, start.under(), None, row);
            }
        }
    }

    /// The units of the mark `declarer` puts on `attribute`, by value, when they are held by `comparison`.
    pub(super) fn marked(&self, declarer: &Declarer, attribute: Uuid, comparison: &Comparison) -> Indexed<'_> {
        match self.unique.get(declarer).and_then(|marks| marks.get(&attribute)) {
            Some(marked) if marked.is_by(comparison) => Indexed::ByValue(marked),
            Some(_) | None => Indexed::EveryUnit,
        }
    }

    /// The marks of the declaration of a unit started under `under`, held in `unique` with no unit, once. A kind no version of which is
    /// in force, or a mod that does not read under it, marks nothing that can be read: the declaration stays not held, so it is
    /// answered `Indexed::EveryUnit`, and is read again when the kinds in force change.
    fn started(unique: &mut BTreeMap<Declarer, BTreeMap<Uuid, Marked>>, kinds: &WallKinds, under: &Under) {
        let declarer = Declarer::of(under);
        if unique.contains_key(&declarer) {
            return;
        }
        let Some(in_force) = kinds.in_force(under.name()) else { return };
        let Ok(held) = modding(under, in_force) else { return };
        let marks = held.unique_attributes().into_iter().filter_map(|attribute| held.unique_comparison(attribute).map(|comparison| (attribute, Marked::by(comparison)))).collect();
        let _first = unique.insert(declarer, marks);
    }

    /// `row` in `unique` as the last fact of its attribute of a unit under `under`, after `earlier`: the value the unit stated before is
    /// left and the one it states now is held; a fact taken back states none.
    fn stated(unique: &mut BTreeMap<Declarer, BTreeMap<Uuid, Marked>>, under: &Under, earlier: Option<&FactRow<Read>>, row: &FactRow<Read>) {
        let Some(marked) = unique.get_mut(&Declarer::of(under)).and_then(|marks| marks.get_mut(&row.attribute())) else { return };
        if let Some(was) = earlier {
            match was.stance() {
                Stance::Assert => marked.leaves(was.unit(), was.value()),
                Stance::Retract => {}
            }
        }
        match row.stance() {
            Stance::Assert => marked.states(row.unit(), row.value()),
            Stance::Retract => {}
        }
    }
}
