//! Builds the plan of an act from its content.

use crate::cause::Cause;
use crate::command::{Changed, Content, FactAsk, Founds, Realized};
use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::pinning::Pinning;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::act_plan::stated::Stated;
use crate::kind_rules::kinds::{HeldState, JudgedUnder, WallKinds};
use crate::kind_rules::refusal::Rule;
use base::fact::FactValue;
use base::id::Uuid;
use record::start::Under;
use std::collections::{BTreeMap, BTreeSet};

impl ActPlan {
    /// The plan of an act: its starts, its changes, its paths and its memberships, read against what the writer stands on.
    /// `kinds` names the attribute each unit's state is stated by, through the kind the unit is pinned to. It is asked with no word that
    /// `standing` keeps its counts under `kinds`, so each count is made by reading the members; the writer states it (`judged_under`).
    ///
    /// # Errors
    /// As `judged_under`.
    pub fn of(content: &Content, standing: &impl Standing, kinds: &WallKinds, time: i64) -> Result<Self, Cause> {
        Self::judged_under(content, standing, &JudgedUnder::Other(kinds), time)
    }

    /// The plan of an act, as `of`, under the kinds `judged` states: the ones in force, whose kept counts are read, or others.
    ///
    /// # Errors
    /// `LegsNotBalanced` for a path whose amount has no negation, which no path of a transaction has.
    pub(crate) fn judged_under(content: &Content, standing: &impl Standing, judged: &JudgedUnder<'_>, time: i64) -> Result<Self, Cause> {
        let kinds = judged.kinds();
        let mut plan = Self::acted(Self::acting_of(content), time);
        if let Founds::Wall | Founds::Automated(_) = content.founding() {
            plan = plan.founded();
        }
        if let Realized::Kind((name, version)) = content.calling_kind() {
            plan = plan.calls(Under::of(name, version).map_err(Rule::from).map_err(Cause::Kind)?, time);
        }
        for starting in content.starts() {
            let asserted = starting.facts().iter().filter(|ask| matches!(ask.stance(), record::fact::Stance::Assert)).map(FactAsk::attribute).collect();
            let pin = starting.kind().clone();
            // Keyed by attribute: the first assertion of an attribute is the one the start states, as the kind reads it.
            let mut values: BTreeMap<Uuid, FactValue> = BTreeMap::new();
            for ask in starting.facts().iter().filter(|ask| matches!(ask.stance(), record::fact::Stance::Assert)) {
                let _first = values.entry(ask.attribute()).or_insert_with(|| ask.value().clone());
            }
            if let Founds::Wall | Founds::Automated(_) = content.founding() {
                // The founding act names its first agent's start state: the first state of the kind it carries, which the kind's own
                // start check then judges. No attribute is declared before the founding act, so the state is read here and no fact row
                // of it is written. A start that states its state itself keeps what it states, which the kind's start check judges
                // against the same first state, so the engine adds the first state only where the start states none.
                let held = kinds.resolved(&pin).map_err(Cause::Kind)?;
                let (state, first) = held.start().map_err(Cause::Kind)?;
                let named = FactValue::text(first).map_err(|refused| Cause::Kind(Rule::from(refused)))?;
                match values.entry(state) {
                    std::collections::btree_map::Entry::Vacant(unstated) => {
                        let _first = unstated.insert(named);
                    }
                    std::collections::btree_map::Entry::Occupied(_stated_by_the_start) => {}
                }
            }
            plan = plan.unit(starting.unit(), pin).began(starting.unit()).unit_states(starting.unit(), values, asserted);
        }
        for change in content.changes() {
            if let Changed::Unit(unit) = change.changed() {
                let pin = match plan.units.get(&unit) {
                    Some(touched) => touched.clone(),
                    None => Self::kind_of(standing, unit)?,
                };
                plan = plan.unit_changed(change, unit, &pin, standing, kinds)?.unit(unit, pin);
            }
        }
        // A path changes both its units (design.md 5: "A path lowers one holding and raises another"), so a unit the act changes only by
        // a path stands in the plan with the facts it holds, as a changed one does, and meets its kind's checks through the same door.
        for each in content.moves() {
            let lowered = record::amount::checked_sub(0, each.amount()).map_err(Cause::of_record)?;
            for (unit, minor) in [(each.from(), lowered), (each.to(), each.amount())] {
                let pin = match plan.units.get(&unit) {
                    Some(touched) => touched.clone(),
                    None => Self::kind_of(standing, unit)?,
                };
                if !plan.facts.contains_key(&unit) {
                    let held = Self::standing_facts(standing, unit, &*kinds.resolved(&pin).map_err(Cause::Kind)?, &BTreeSet::new())?;
                    // A unit the act reaches only by a path states no fact: stated here, where it is known, as a start or a change states its own.
                    plan = plan.unit_states(unit, held, BTreeSet::new());
                }
                plan = plan.unit(unit, pin).leg(unit, each.measure(), minor);
            }
        }
        let plan = plan.told(standing, kinds)?.blocks_of(content, standing, judged)?;
        plan.peered(standing, kinds)
    }

    /// The kind property of `unit`, a unit the act changes that it does not start, as `standing` holds it.
    ///
    /// # Errors
    /// `UnitWithoutKind` for a grant node or an id no unit of the wall has.
    fn kind_of(standing: &impl Standing, unit: Uuid) -> Result<Under, Cause> {
        match standing.pin_of(unit) {
            Pinning::Under(pin) => Ok(pin),
            Pinning::GrantNode | Pinning::UnknownUnit => Err(Cause::Kind(Rule::UnitWithoutKind)),
        }
    }

    /// What `unit` states of `attribute` as the act has left it so far: the value an earlier part of the act left it stating, or, of a
    /// unit the act does not start, what `standing` holds. A unit the act starts stood nowhere before it.
    pub(super) fn stated_so_far(&self, standing: &impl Standing, unit: Uuid, attribute: Uuid) -> Stated {
        match (self.facts.get(&unit).and_then(|stating| stating.after.get(&attribute)), self.began.contains(&unit)) {
            (Some(value), true | false) => Stated::Holds(value.clone()),
            (None, true) => Stated::NeverStated,
            (None, false) => standing.fact(unit, attribute),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ActPlan, Pinning, Standing, Stated, Under};
    use crate::command::{Changing, Content, Starting};
    use crate::kind_rules::act_plan::{AssertedBy, Blocks, InMeasure};
    use crate::kind_rules::kinds::{Held, WallKinds};
    use crate::kind_rules::row::Declaration;
    use base::id::Uuid;
    use record::value::{Permit, Sides};
    use std::collections::{BTreeMap, BTreeSet};
    use support::failure::{Failure, same};
    use unit::access::Access;
    use unit::records::{Entity, Sensitivity};
    use unit::shelf::Shelf;

    /// A standing that holds one unit, `0`, under the pin `1`, and no other.
    struct Holding(Uuid, Under);

    impl Standing for Holding {
        fn fact(&self, _unit: Uuid, _attribute: Uuid) -> Stated {
            Stated::NeverStated
        }

        fn pin_of(&self, unit: Uuid) -> Pinning {
            if unit == self.0 { Pinning::Under(self.1.clone()) } else { Pinning::UnknownUnit }
        }

        fn facts_of(&self, _unit: Uuid) -> Vec<base::fact::Fact> {
            Vec::new()
        }

        fn nodes_pinned(&self, _kind: &str) -> BTreeMap<Uuid, BTreeSet<Uuid>> {
            BTreeMap::new()
        }

        fn units_pinned(&self, _kind: &str) -> Vec<Uuid> {
            Vec::new()
        }

        fn nodes_holding(&self, _unit: Uuid) -> BTreeSet<Uuid> {
            BTreeSet::new()
        }

        fn blocks_containing(&self, _unit: Uuid) -> Blocks {
            Blocks::NotBuilt
        }

        fn agent_of(&self, _unit: Uuid, _attribute: Uuid) -> AssertedBy {
            AssertedBy::NeverStated
        }

        fn holding_of(&self, _unit: Uuid, _measure: Uuid) -> InMeasure {
            InMeasure::NeverOpened
        }
    }

    /// A start that states a pin makes a plan that touches the unit under that pin; a change of a unit the standing holds under its
    /// own pin is touched under that pin. Every unit has a kind (founder-rulings.md, atoms-and-units), so the wall holds "kind alpha"
    /// in force and the standing pins the changed unit to it.
    #[test]
    fn correct_the_plan_of_a_content_reads_the_kind_the_starts_hold() -> Result<(), Failure> {
        let wall = base::id::issue();
        let body = Entity::new(base::id::issue(), "open", Sensitivity::NotSensitive, Access::Open)?;
        let (_shelf, version) = Shelf::<Entity>::of(wall).declared("kind alpha", body)?;
        let kinds = WallKinds::of(wall).declared(&Declaration::of(wall, base::id::issue(), Held::Entity(version)))?;
        let sides = Sides::declare(Permit::Refused, Permit::Refused);
        let under = Under::of("kind alpha", 1)?;
        let starting = Starting::restored(base::id::issue(), sides, under, base::id::issue());
        let unit = starting.unit();
        let changed = base::id::issue();
        let other = Changing::new(changed);
        let standing = Holding(changed, Under::of("kind alpha", 1)?);
        let content = Content::new(String::from("reason"), Vec::new()).starting(starting).changing(other);
        let plan = ActPlan::of(&content, &standing, &kinds, 0)?;
        let pin = Under::of("kind alpha", 1)?;
        same("the pin the plan reads of the started unit", &plan.pin_of(unit), &Some(&pin))?;
        same("the units the plan touches", &plan.units().count(), &2)
    }
}
