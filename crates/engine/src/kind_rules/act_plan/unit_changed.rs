//! Reads one change of a unit into the plan, the unit started before the act or by it.

use crate::cause::Cause;
use crate::command::{Changing, FactAsk};
use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::act_plan::stated::Stated;
use crate::kind_rules::kinds::{HeldKind, HeldState, StateOf, WallKinds};
use crate::kind_rules::refusal::Rule;
use base::fact::FactValue;
use base::id::Uuid;
use record::start::Under;
use std::collections::{BTreeMap, BTreeSet};

impl ActPlan {
    /// The plan with the facts `change` leaves the unit `unit` stating and the state step it takes, `unit` held to the kind `pin` names.
    /// What the unit states before the change is what the act has left it stating so far, its start's facts among them, or what
    /// `standing` holds of a unit the act has not touched: one rule for a unit the act starts and for every other.
    ///
    /// # Errors
    /// `NodeStateUnreadable` for a state asked or held in a value that names no state; `StateMissing` for a change that takes the state
    /// back; `Unopened` as a cause for a sensitive value that cannot be opened; the refusal of a pin's kind.
    pub(super) fn unit_changed(mut self, change: &Changing, unit: Uuid, pin: &Under, standing: &impl Standing, kinds: &WallKinds) -> Result<Self, Cause> {
        self = self.continuing(unit);
        // Keyed by attribute: the last assertion of each attribute the change asks, as the kind reads the state it reaches.
        let last_asserted: BTreeMap<Uuid, &FactAsk> = change.facts().iter().filter(|ask| matches!(ask.stance(), record::fact::Stance::Assert)).map(|ask| (ask.attribute(), ask)).collect();
        let held = kinds.resolved(pin).map_err(Cause::Kind)?;
        // A state asked or held in a value that names no state, or a stateful unit that holds no state, is refused, never
        // left out of the steps judged.
        if let StateOf::By(attribute) = held.state()
            && let Some(asked) = last_asserted.get(&attribute)
        {
            let to = asked.value().text_or(Cause::Kind(Rule::NodeStateUnreadable))?;
            match self.stated_so_far(standing, unit, attribute) {
                // A state the unit holds is left only by a step its kind names, the same state included: a statement of
                // the state the unit already holds is the step from it to itself, refused unless the kind names it, so a
                // move the state permits once is refused the second time (design.md section 6, Jobs: "the state permits
                // the move once, so a second repair is refused by its state or its grant").
                Stated::Holds(was) => {
                    let from = was.text_or(Cause::Kind(Rule::NodeStateUnreadable))?;
                    self = self.step(unit, from, to);
                }
                // A founding start names the state its kind starts in but writes no fact row of it (no attribute is
                // declared before the founding act), so a unit that has never stated its state stands in its kind's
                // first state, and a first statement of it is judged from there. A first statement of that same state
                // writes the state's first row and moves nothing, so it records no step.
                Stated::NeverStated => {
                    let first = FactValue::text(held.start().map_err(Cause::Kind)?.1).map_err(|refused| Cause::Kind(Rule::from(refused)))?;
                    let from = first.text_or(Cause::Kind(Rule::NodeStateUnreadable))?;
                    if from != to {
                        self = self.step(unit, from, to);
                    }
                }
                // A state taken back is an absence no state can be read from.
                Stated::TakenBack => return Err(Cause::Kind(Rule::NodeStateUnreadable)),
                Stated::Sealed(unopened) => return Err(unopened.cause()),
            }
        }
        // A required fact stays required after the start: a kind requires its state attribute from the start (founder-rulings.md,
        // 2026-11-12: "state and facts are also required."), and every declaration that requires a fact whose attribute the kind
        // describes requires it too. A change whose last ask of any of them is a taking back is refused, so no unit takes a required
        // fact back and goes on.
        let required = standing.required_attributes()?;
        let own: BTreeSet<Uuid> = held.named_attributes().into_iter().collect();
        let mut must_hold: BTreeSet<Uuid> = required.into_iter().filter(|attribute| own.contains(attribute)).collect();
        if let StateOf::By(attribute) = held.state() {
            let _state = must_hold.insert(attribute);
        }
        for attribute in &must_hold {
            if change.facts().iter().rfind(|ask| ask.attribute() == *attribute).is_some_and(|ask| matches!(ask.stance(), record::fact::Stance::Retract)) {
                return Err(Cause::Kind(Rule::Unit(unit::refusal::Refusal::StateMissing)));
            }
        }
        // A fact the kind marks fixed (write once) is changed or taken back only after its first assertion is allowed; any later
        // change or retract, or a second statement of it in the same change, is refused. A fixed fact a unit does not hold yet may
        // be asserted once.
        for attribute in held.fixed_attributes() {
            let mut seen_assertion = false;
            for ask in change.facts().iter().filter(|ask| ask.attribute() == attribute) {
                let holds_before = !matches!(self.stated_so_far(standing, unit, attribute), Stated::NeverStated | Stated::TakenBack);
                if holds_before || seen_assertion {
                    return Err(Cause::Kind(Rule::Unit(unit::refusal::Refusal::FactFixed)));
                }
                if matches!(ask.stance(), record::fact::Stance::Assert) {
                    seen_assertion = true;
                }
            }
        }
        let asserted: BTreeSet<Uuid> = last_asserted.keys().copied().collect();
        let after = self.after(change.facts(), standing, unit, &held)?;
        Ok(self.unit_states(unit, after, asserted))
    }
}
