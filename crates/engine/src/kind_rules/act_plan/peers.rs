//! Reads the wall's other units a unique mark is compared with into the plan.

use crate::cause::Cause;
use crate::kind_rules::act_plan::declarer::Declarer;
use crate::kind_rules::act_plan::indexed::Indexed;
use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::pinning::Pinning;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::act_plan::stated::Stated;
use crate::kind_rules::kinds::{HeldFacts, WallKinds};
use base::fact::FactValue;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};
use unit::unique::{UniqueKey, UniqueValue};

impl ActPlan {
    /// The plan with the wall's other units the judge's uniqueness check compares, for each declaration the act touches that holds a
    /// unique key, read without reaching the database (`Standing` is memory). A kind's key binds the kind's unmodded units; a mod's
    /// key binds the units under that same version of the kind, its mod's body among them.
    ///
    /// A key the standing holds by value (`Indexed::ByValue`) is answered by a keyed read of each tuple the act's units state, so only
    /// the units that hold one of them are read. For any other key (`Indexed::EveryUnit`, whose cases it names) every unit of the
    /// declaration is read, each fact of the key by its own attribute, so a sensitive value of a peer that no rule compares is never
    /// opened, and a unique one that cannot be opened refuses the act (`Stated::Sealed`).
    ///
    /// # Errors
    /// The refusal of a pin's kind, as the judge reads it (`UnitOfNoKindInForce`); `Unopened` as a cause for a unique value of a
    /// peer that cannot be opened.
    pub(super) fn peered(mut self, standing: &impl Standing, kinds: &WallKinds) -> Result<Self, Cause> {
        for (declarer, keys) in self.marks_touched(kinds)? {
            let mut unindexed: BTreeSet<Uuid> = BTreeSet::new();
            let mut found: BTreeMap<Uuid, BTreeSet<Uuid>> = BTreeMap::new();
            for key in &keys {
                match standing.indexed_key(&declarer, key) {
                    Indexed::ByValue(marked) => {
                        let attributes: BTreeSet<Uuid> = key.attributes().collect();
                        for tuple in self.stated_tuples(&declarer, key) {
                            let holding: Vec<Uuid> = marked.stating_tuple(&tuple).collect();
                            for unit in holding {
                                match found.entry(unit) {
                                    std::collections::btree_map::Entry::Occupied(mut held) => {
                                        held.get_mut().extend(attributes.iter().copied());
                                    }
                                    std::collections::btree_map::Entry::Vacant(first) => {
                                        let _facts = first.insert(attributes.clone());
                                    }
                                }
                            }
                        }
                    }
                    Indexed::EveryUnit => {
                        for attribute in key.attributes() {
                            let _new = unindexed.insert(attribute);
                        }
                    }
                }
            }
            for (unit, attributes) in found {
                self = self.peer(standing, &declarer, unit, &attributes)?;
            }
            if unindexed.is_empty() {
                continue;
            }
            for unit in standing.units_pinned(declarer.name()) {
                let pin = match standing.pin_of(unit) {
                    Pinning::Under(pin) => pin,
                    Pinning::GrantNode | Pinning::UnknownUnit => continue,
                };
                if Declarer::of(&pin) != declarer {
                    continue;
                }
                self = self.peer(standing, &declarer, unit, &unindexed)?;
            }
        }
        Ok(self)
    }

    /// Each declaration the act touches that holds a unique key, with the ordered keys it declares.
    fn marks_touched(&self, kinds: &WallKinds) -> Result<BTreeMap<Declarer, Vec<UniqueKey>>, Cause> {
        let mut touched: BTreeMap<Declarer, Vec<UniqueKey>> = BTreeMap::new();
        for pin in self.units.values() {
            let held = kinds.resolved(pin).map_err(Cause::Kind)?;
            let keys: Vec<UniqueKey> = held.unique_keys().to_vec();
            if !keys.is_empty() {
                // Every unit of one declaration is held to one version of it, so each gives the same keys.
                let _same = touched.insert(Declarer::of(pin), keys);
            }
        }
        Ok(touched)
    }

    /// The tuples the act's units under `declarer` state for `key` after the act.
    fn stated_tuples(&self, declarer: &Declarer, key: &UniqueKey) -> Vec<Vec<UniqueValue>> {
        let mut tuples = Vec::new();
        for (unit, stating) in &self.facts {
            if let Some(pin) = self.units.get(unit)
                && Declarer::of(pin) == *declarer
                && let Some(tuple) = key.tuple(&stating.after)
            {
                tuples.push(tuple);
            }
        }
        tuples
    }

    /// The plan with `unit` a peer of `declarer`, holding what it states of `attributes` before the act.
    fn peer(mut self, standing: &impl Standing, declarer: &Declarer, unit: Uuid, attributes: &BTreeSet<Uuid>) -> Result<Self, Cause> {
        let mut facts: BTreeMap<Uuid, FactValue> = BTreeMap::new();
        for attribute in attributes {
            match standing.fact(unit, *attribute) {
                Stated::Holds(value) => {
                    let _first = facts.insert(*attribute, value);
                }
                Stated::NeverStated | Stated::TakenBack => {}
                Stated::Sealed(unopened) => return Err(unopened.cause()),
            }
        }
        match self.peers.entry(declarer.clone()) {
            std::collections::btree_map::Entry::Occupied(mut units) => match units.get_mut().entry(unit) {
                std::collections::btree_map::Entry::Occupied(mut held) => held.get_mut().extend(facts),
                std::collections::btree_map::Entry::Vacant(first) => {
                    let _facts = first.insert(facts);
                }
            },
            std::collections::btree_map::Entry::Vacant(first) => {
                let _unit = first.insert(BTreeMap::from([(unit, facts)]));
            }
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use crate::command::{Content, FactAsk, Starting};
    use crate::kind_rules::act_plan::{ActPlan, AssertedBy, Blocks, Declarer, InMeasure, Indexed, Marked, Pinning, Standing, Stated};
    use crate::kind_rules::kinds::{Held, WallKinds};
    use crate::kind_rules::row::Declaration;
    use base::fact::FactValue;
    use base::id::{self, Uuid};
    use record::fact::Stance;
    use record::start::Under;
    use std::cell::Cell;
    use std::collections::{BTreeMap, BTreeSet};
    use support::failure::{Failure, same};
    use unit::access::Access;
    use unit::records::{Entity, Sensitivity, Stateful};
    use unit::shelf::Shelf;
    use unit::unique::{Comparison, UniqueKey};

    /// A standing of units of one kind, each stating one value of one attribute, that counts the facts read of it. `index` is the
    /// units by value, or none for a standing that holds no index.
    struct Counted {
        under: Under,
        values: BTreeMap<Uuid, FactValue>,
        attribute: Uuid,
        index: Option<Marked>,
        read: Cell<Option<usize>>,
    }

    impl Standing for Counted {
        fn fact(&self, unit: Uuid, attribute: Uuid) -> Stated {
            self.read.set(self.read.get().and_then(|held| held.checked_add(1)));
            match self.values.get(&unit) {
                Some(value) if attribute == self.attribute => Stated::Holds(value.clone()),
                Some(_) | None => Stated::NeverStated,
            }
        }

        fn facts_of(&self, _unit: Uuid) -> Vec<base::fact::Fact> {
            Vec::new()
        }

        fn pin_of(&self, unit: Uuid) -> Pinning {
            if self.values.contains_key(&unit) { Pinning::Under(self.under.clone()) } else { Pinning::UnknownUnit }
        }

        fn nodes_pinned(&self, _kind: &str) -> BTreeMap<Uuid, BTreeSet<Uuid>> {
            BTreeMap::new()
        }

        fn units_pinned(&self, _kind: &str) -> Vec<Uuid> {
            self.values.keys().copied().collect()
        }

        fn indexed(&self, _declarer: &Declarer, attribute: Uuid, comparison: &Comparison) -> Indexed<'_> {
            let key = UniqueKey::single(attribute, comparison.clone());
            match &self.index {
                Some(marked) if marked.is_by(&key) => Indexed::ByValue(marked),
                Some(_) | None => Indexed::EveryUnit,
            }
        }

        fn nodes_holding(&self, _unit: Uuid) -> BTreeSet<Uuid> {
            BTreeSet::new()
        }

        fn agent_of(&self, _unit: Uuid, _attribute: Uuid) -> AssertedBy {
            AssertedBy::NeverStated
        }

        fn holding_of(&self, _unit: Uuid, _measure: Uuid) -> InMeasure {
            InMeasure::NeverOpened
        }

        fn blocks_containing(&self, _unit: Uuid) -> Blocks {
            Blocks::NotBuilt
        }
    }

    /// A start beside 1,000 units of its kind reads the one unit that holds its value, or none, when the standing holds them by
    /// value, and every one of them when it does not; the judge answers the same either way (docs/defects.md row 38).
    #[test]
    fn load_a_start_reads_only_the_units_that_hold_its_unique_value() -> Result<(), Failure> {
        let (wall, state, attribute) = (id::issue(), id::issue(), id::issue());
        let body = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)
            .and_then(|kind| kind.with(attribute, Sensitivity::NotSensitive))
            .and_then(|kind| kind.unique_by(attribute, Comparison::ignoring_case()))?;
        let key = body.unique_keys().first().ok_or_else(|| Failure::missing("the unique key", &body))?.clone();
        let (_shelf, version) = Shelf::<Entity>::of(wall).declared("account", body)?;
        let starting = Starting::of_version(&version)?;
        let kinds = WallKinds::of(wall).declared(&Declaration::of(wall, id::issue(), Held::Entity(version)))?;
        let mut values = BTreeMap::new();
        let mut marked = Marked::by(key);
        for number in 0_u32..1_000_u32 {
            let (unit, value) = (id::issue(), FactValue::text(format!("holder {number}"))?);
            marked.states(unit, &BTreeMap::from([(attribute, value.clone())]));
            let _first = values.insert(unit, value);
        }
        for (value, peers, code) in [("HOLDER 7", 1, Some("JG1213")), ("nobody", 0, None)] {
            for (index, reads) in [(Some(marked.clone()), peers), (None, 1_000)] {
                let standing = Counted { under: Under::of("account", 1)?, values: values.clone(), attribute, index, read: Cell::new(Some(0)) };
                let starts = starting
                    .clone()
                    .stating(FactAsk::new(state, FactValue::text("open")?, Stance::Assert))
                    .stating(FactAsk::new(attribute, FactValue::text(value)?, Stance::Assert));
                let content = Content::new(String::from("starts an account"), Vec::new()).starting(starts);
                let plan = ActPlan::of(&content, &standing, &kinds, 0)?;
                let judged = kinds.judge(&plan).err().map(|cause| cause.code());
                let read = standing.read.get().ok_or(Failure::overflow("the count of facts read"))?;
                same("the facts read and the refusal's code", &(read, judged), &(reads, code)).map_err(|failure| failure.within(value))?;
            }
        }
        Ok(())
    }
}
