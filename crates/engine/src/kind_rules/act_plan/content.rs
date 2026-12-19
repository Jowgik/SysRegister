//! Builds the plan of an act from its content.

use crate::cause::Cause;
use crate::command::{Changed, Content, FactAsk, Founds, Realized};
use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::pinning::Pinning;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::act_plan::stated::Stated;
use crate::kind_rules::kinds::{HeldState, StateOf, WallKinds};
use crate::kind_rules::refusal::Rule;
use base::fact::FactValue;
use base::id::Uuid;
use record::start::Under;
use std::collections::{BTreeMap, BTreeSet};

impl ActPlan {
    /// The plan of an act: its starts, its changes, its paths and its memberships, read against what the writer stands on.
    /// `kinds` names the attribute each unit's state is stated by, through the kind the unit is pinned to.
    ///
    /// # Errors
    /// `LegsNotBalanced` for a path whose amount has no negation, which no path of a transaction has.
    pub fn of(content: &Content, standing: &impl Standing, kinds: &WallKinds, time: i64) -> Result<Self, Cause> {
        let mut plan = Self::acted(Self::acting_of(content), time);
        if let Founds::Wall | Founds::Automated(_) = content.founding() {
            plan = plan.founded();
        }
        if let Realized::Kind((name, version)) = content.calling_kind() {
            plan = plan.calls(Under::of(name, version).map_err(Rule::from).map_err(Cause::Kind)?, time);
        }
        let mut started: BTreeSet<Uuid> = BTreeSet::new();
        for starting in content.starts() {
            let _new = started.insert(starting.unit());
            let asserted = starting.facts().iter().filter(|ask| matches!(ask.stance(), record::fact::Stance::Assert)).map(FactAsk::attribute).collect();
            let pin = starting.kind().clone();
            // Keyed by attribute: the first assertion of an attribute is the one the start states, as the kind reads it.
            let mut stated: BTreeMap<Uuid, FactValue> = BTreeMap::new();
            for ask in starting.facts().iter().filter(|ask| matches!(ask.stance(), record::fact::Stance::Assert)) {
                let _first = stated.entry(ask.attribute()).or_insert_with(|| ask.value().clone());
            }
            if let Founds::Wall | Founds::Automated(_) = content.founding() {
                // The founding act names its first agent's start state: the first state of the kind it carries, which the kind's own
                // start check then judges. No attribute is declared before the founding act, so the state is read here and no fact row
                // of it is written. A start that states its state itself keeps what it states, which the kind's start check judges
                // against the same first state, so the engine adds the first state only where the start states none.
                let held = kinds.resolved(&pin).map_err(Cause::Kind)?;
                let (state, first) = held.start().map_err(Cause::Kind)?;
                let named = FactValue::text(first).map_err(|refused| Cause::Kind(Rule::from(refused)))?;
                match stated.entry(state) {
                    std::collections::btree_map::Entry::Vacant(unstated) => {
                        let _first = unstated.insert(named);
                    }
                    std::collections::btree_map::Entry::Occupied(_stated_by_the_start) => {}
                }
            }
            plan = plan.unit(starting.unit(), pin).began(starting.unit()).unit_states(starting.unit(), stated, asserted);
        }
        for change in content.changes() {
            if let Changed::Unit(unit) = change.changed() {
                // Keyed by attribute: the last assertion of each attribute the change asks, as the kind reads the state it reaches.
                let last_asserted: BTreeMap<Uuid, &FactAsk> = change.facts().iter().filter(|ask| matches!(ask.stance(), record::fact::Stance::Assert)).map(|ask| (ask.attribute(), ask)).collect();
                let pin = match plan.units.get(&unit) {
                    Some(touched) => touched.clone(),
                    None => Self::kind_of(standing, unit)?,
                };
                if !started.contains(&unit) {
                    let held = kinds.resolved(&pin).map_err(Cause::Kind)?;
                    // A state asked or held in a value that names no state, or a stateful unit that holds no state, is refused, never
                    // left out of the steps judged.
                    if let StateOf::By(attribute) = held.state()
                        && let Some(asked) = last_asserted.get(&attribute)
                    {
                        let to = asked.value().text_or(Cause::Kind(Rule::NodeStateUnreadable))?;
                        match standing.fact(unit, attribute) {
                            // A state the unit holds is left only by a step its kind names, the same state included: a statement of
                            // the state the unit already holds is the step from it to itself, refused unless the kind names it, so a
                            // move the state permits once is refused the second time (design.md section 6, Jobs: "the state permits
                            // the move once, so a second repair is refused by its state or its grant").
                            Stated::Holds(was) => {
                                let from = was.text_or(Cause::Kind(Rule::NodeStateUnreadable))?;
                                plan = plan.step(unit, from, to);
                            }
                            // A founding start names the state its kind starts in but writes no fact row of it (no attribute is
                            // declared before the founding act), so a unit that has never stated its state stands in its kind's
                            // first state, and a first statement of it is judged from there. A first statement of that same state
                            // writes the state's first row and moves nothing, so it records no step.
                            Stated::NeverStated => {
                                let first = FactValue::text(held.start().map_err(Cause::Kind)?.1).map_err(|refused| Cause::Kind(Rule::from(refused)))?;
                                let from = first.text_or(Cause::Kind(Rule::NodeStateUnreadable))?;
                                if from != to {
                                    plan = plan.step(unit, from, to);
                                }
                            }
                            // A state taken back is an absence no state can be read from.
                            Stated::TakenBack => return Err(Cause::Kind(Rule::NodeStateUnreadable)),
                            Stated::Sealed(unopened) => return Err(unopened.cause()),
                        }
                    }
                    // The kind requires a state of every unit from its start (founder-rulings.md, 2026-11-12: "state and facts are also
                    // required."), so a change whose last ask of the state is a taking back is refused; a change that states other
                    // facts leaves the state the unit holds as it is.
                    if let StateOf::By(attribute) = held.state()
                        && change.facts().iter().rfind(|ask| ask.attribute() == attribute).is_some_and(|ask| matches!(ask.stance(), record::fact::Stance::Retract))
                    {
                        return Err(Cause::Kind(Rule::Unit(unit::refusal::Refusal::StateMissing)));
                    }
                    let asserted = change.facts().iter().filter(|ask| matches!(ask.stance(), record::fact::Stance::Assert)).map(FactAsk::attribute).collect();
                    plan = plan.unit_states(unit, Self::after(change.facts(), standing, unit, &held)?, asserted);
                }
                plan = plan.unit(unit, pin);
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
        let plan = plan.told(standing, kinds)?.blocks_of(content, standing, kinds)?;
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
    fn correct_the_plan_of_a_content_reads_the_kind_the_starts_hold() -> Result<(), String> {
        let wall = base::id::issue();
        let body = Entity::new(base::id::issue(), "open", Sensitivity::NotSensitive, Access::Open).map_err(|failure| format!("{failure:?}"))?;
        let (_shelf, version) = Shelf::<Entity>::of(wall).declared("kind alpha", body).map_err(|failure| format!("{failure:?}"))?;
        let kinds = WallKinds::of(wall).declared(&Declaration::of(wall, base::id::issue(), Held::Entity(version))).map_err(|failure| format!("{failure:?}"))?;
        let sides = Sides::declare(Permit::Refused, Permit::Refused);
        let under = record::start::Under::of("kind alpha", 1).map_err(|failure| format!("{failure:?}"))?;
        let starting = Starting::restored(base::id::issue(), sides, under, base::id::issue());
        let unit = starting.unit();
        let changed = base::id::issue();
        let other = Changing::new(changed);
        let standing = Holding(changed, Under::of("kind alpha", 1).map_err(|failure| format!("{failure:?}"))?);
        let content = Content::new(String::from("reason"), Vec::new()).starting(starting).changing(other);
        let plan = ActPlan::of(&content, &standing, &kinds, 0).map_err(|cause| cause.code().to_owned())?;
        let pin = Under::of("kind alpha", 1).map_err(|failure| format!("{failure:?}"))?;
        let want = Some(&pin);
        if plan.pin_of(unit) == want && plan.units().count() == 2 { Ok(()) } else { Err(format!("the plan read {plan:?}")) }
    }
}
