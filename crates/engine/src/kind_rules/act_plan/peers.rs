//! Reads the wall's other units a unique mark is compared with into the plan.

use crate::cause::Cause;
use crate::kind_rules::act_plan::declarer::Declarer;
use crate::kind_rules::act_plan::indexed::Indexed;
use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::pinning::Pinning;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::act_plan::stated::Stated;
use crate::kind_rules::kinds::{HeldFacts, WallKinds};
use crate::kind_rules::refusal::Rule;
use base::fact::FactValue;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};
use unit::unique::Comparison;

impl ActPlan {
    /// The plan with the wall's other units the judge's uniqueness check compares, for each declaration the act touches that holds a
    /// unique fact, read without reaching the database (`Standing` is memory). A kind's mark binds the kind's unmodded units; a mod's
    /// mark binds the units under that same version of the kind, its mod's body among it.
    ///
    /// A mark the standing holds by value (`Indexed::ByValue`) is answered by a keyed read of each value the act's units state, so only
    /// the units that hold one of them are read. For any other mark (`Indexed::EveryUnit`, whose cases it names) every unit of the
    /// declaration is read, each marked attribute by its own key, so a sensitive value of a peer that no rule compares is never opened,
    /// and a unique one that cannot be opened refuses the act (`Stated::Sealed`).
    ///
    /// # Errors
    /// The refusal of a pin's kind, as the judge reads it (`UnitOfNoKindInForce`); `Unopened` as a cause for a unique value of a
    /// peer that cannot be opened.
    pub(super) fn peered(mut self, standing: &impl Standing, kinds: &WallKinds) -> Result<Self, Cause> {
        for (declarer, marks) in self.marks_touched(kinds)? {
            let mut unindexed: BTreeSet<Uuid> = BTreeSet::new();
            for (attribute, comparison) in marks {
                match standing.indexed(&declarer, attribute, &comparison) {
                    Indexed::ByValue(marked) => {
                        let holding: BTreeSet<Uuid> = self.stated_under(&declarer, attribute).flat_map(|value| marked.stating(value)).collect();
                        for unit in holding {
                            self = self.peer(standing, &declarer, unit, &BTreeSet::from([attribute]))?;
                        }
                    }
                    Indexed::EveryUnit => {
                        let _new = unindexed.insert(attribute);
                    }
                }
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

    /// Each declaration the act touches that holds a unique fact, with the attributes it marks and the comparison of each.
    fn marks_touched(&self, kinds: &WallKinds) -> Result<BTreeMap<Declarer, BTreeMap<Uuid, Comparison>>, Cause> {
        let mut touched: BTreeMap<Declarer, BTreeMap<Uuid, Comparison>> = BTreeMap::new();
        for pin in self.units.values() {
            let held = kinds.resolved(pin).map_err(Cause::Kind)?;
            let mut marks: BTreeMap<Uuid, Comparison> = BTreeMap::new();
            for attribute in held.unique_attributes() {
                let comparison = held.unique_comparison(attribute).ok_or(Cause::Kind(Rule::Unit(unit::refusal::Refusal::AttributeNotInKind)))?;
                let _first = marks.insert(attribute, comparison);
            }
            if !marks.is_empty() {
                // Every unit of one declaration is held to one version of it, so each gives the same marks.
                let _same = touched.insert(Declarer::of(pin), marks);
            }
        }
        Ok(touched)
    }

    /// The values the act's units under `declarer` state of `attribute` after the act.
    fn stated_under<'a>(&'a self, declarer: &'a Declarer, attribute: Uuid) -> impl Iterator<Item = &'a FactValue> + 'a {
        self.facts.iter().filter(|(unit, _stating)| self.units.get(*unit).is_some_and(|pin| Declarer::of(pin) == *declarer)).filter_map(move |(_unit, stating)| stating.after.get(&attribute))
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
    use unit::access::Access;
    use unit::records::{Entity, Sensitivity, Stateful};
    use unit::shelf::Shelf;
    use unit::unique::Comparison;

    fn shown<E: std::fmt::Debug>(failure: E) -> String {
        format!("{failure:?}")
    }

    /// A standing of units of one kind, each stating one value of one attribute, that counts the facts read of it. `index` is the
    /// units by value, or none for a standing that holds no index.
    struct Counted {
        under: Under,
        values: BTreeMap<Uuid, FactValue>,
        attribute: Uuid,
        index: Option<Marked>,
        read: Cell<usize>,
    }

    impl Standing for Counted {
        fn fact(&self, unit: Uuid, attribute: Uuid) -> Stated {
            self.read.set(self.read.get().saturating_add(1));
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

        fn indexed(&self, _declarer: &Declarer, _attribute: Uuid, comparison: &Comparison) -> Indexed<'_> {
            match &self.index {
                Some(marked) if marked.is_by(comparison) => Indexed::ByValue(marked),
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
    fn load_a_start_reads_only_the_units_that_hold_its_unique_value() -> Result<(), String> {
        let (wall, state, attribute) = (id::issue(), id::issue(), id::issue());
        let body = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open)
            .and_then(|kind| kind.with(attribute, Sensitivity::NotSensitive))
            .and_then(|kind| kind.unique_by(attribute, Comparison::ignoring_case()))
            .map_err(shown)?;
        let (_shelf, version) = Shelf::<Entity>::of(wall).declared("account", body).map_err(shown)?;
        let starting = Starting::of_version(&version).map_err(shown)?;
        let kinds = WallKinds::of(wall).declared(&Declaration::of(wall, id::issue(), Held::Entity(version))).map_err(shown)?;
        let mut values = BTreeMap::new();
        let mut marked = Marked::by(Comparison::ignoring_case());
        for number in 0..1_000 {
            let (unit, value) = (id::issue(), FactValue::text(format!("holder {number}")).map_err(shown)?);
            marked.states(unit, &value);
            let _first = values.insert(unit, value);
        }
        for (value, peers, code) in [("HOLDER 7", 1, "JG1213"), ("nobody", 0, "ok")] {
            for (index, reads) in [(Some(marked.clone()), peers), (None, 1_000)] {
                let standing = Counted { under: Under::of("account", 1).map_err(shown)?, values: values.clone(), attribute, index, read: Cell::new(0) };
                let starts = starting
                    .clone()
                    .stating(FactAsk::new(state, FactValue::text("open").map_err(shown)?, Stance::Assert))
                    .stating(FactAsk::new(attribute, FactValue::text(value).map_err(shown)?, Stance::Assert));
                let content = Content::new(String::from("starts an account"), Vec::new()).starting(starts);
                let plan = ActPlan::of(&content, &standing, &kinds, 0).map_err(|cause| cause.code().to_owned())?;
                let judged = match kinds.judge(&plan) {
                    Ok(()) => String::from("ok"),
                    Err(cause) => cause.code().to_owned(),
                };
                if standing.read.get() != reads || judged != code {
                    return Err(format!("{value}: want {reads} facts read and {code}, got {} and {judged}", standing.read.get()));
                }
            }
        }
        Ok(())
    }
}
