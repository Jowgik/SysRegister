//! Reads what memory tells of each unit the act starts or changes into the plan.

use crate::cause::Cause;
use crate::kind_rules::act_plan::asserted_by::AssertedBy;
use crate::kind_rules::act_plan::in_measure::InMeasure;
use crate::kind_rules::act_plan::parts::ActPlan;
use crate::kind_rules::act_plan::standing::Standing;
use crate::kind_rules::act_plan::stating::Stating;
use crate::kind_rules::act_plan::told::Told;
use crate::kind_rules::kinds::{Held, WallKinds};
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use operators::rule::{Balance, Earlier};
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use unit::records::Valued;

impl ActPlan {
    /// The plan with what memory tells of each unit the act starts or changes (`Told`): the attributes the act states, who asserted each
    /// fact the unit held before the act (a unit the act starts held none), and what the unit holds in each measure its kind declares
    /// after the act: what memory holds, zero when no leg has reached it yet, plus the legs that land on it. A measure the kind does not
    /// declare is left out, so a rule that reads it is refused `HoldingMissing`.
    ///
    /// # Errors
    /// `AmountOverflow` for a holding whose end, after the whole act, is past what an amount holds.
    pub(super) fn told(mut self, standing: &impl Standing, kinds: &WallKinds) -> Result<Self, Cause> {
        let mut told: BTreeMap<Uuid, Told> = BTreeMap::new();
        // The legs keyed by the unit and the measure they land in, each key's in the order of the act's paths: read by key below.
        let mut keyed_legs: BTreeMap<(Uuid, Uuid), Vec<i64>> = BTreeMap::new();
        for leg in &self.legs {
            let group = match keyed_legs.entry((leg.unit, leg.measure)) {
                Entry::Occupied(held) => held.into_mut(),
                Entry::Vacant(first) => first.insert(Vec::new()),
            };
            group.push(leg.minor);
        }
        for (unit, Stating { after: facts, asserted }) in &self.facts {
            let pin = self.units.get(unit).ok_or(Cause::Kind(Rule::UnitWithoutKind))?;
            let mut balances = Vec::new();
            let kind = kinds.resolved(pin).map_err(Cause::Kind)?;
            // Only an entity kind that declares value has measures; a unit of any other kind is told no holding.
            if let Held::Entity(entity) = &*kind
                && let Valued::Declared { measures, .. } = entity.body().value()
            {
                for &measure in measures {
                    let mut landed = keyed_legs.get(&(*unit, measure)).into_iter().flatten().copied();
                    // A started unit holds zero in each measure its kind declares (design.md section 5: "A holding is per unit, per
                    // measure"; glossary: a unit's measures are declared by its kind), so the unit this act starts reads zero in each
                    // and a rule over it can start the unit. A measure the kind does not declare is not told, and stays refused HoldingMissing.
                    // A unit an earlier act started and no leg ever opened holds nothing the rule can read: a missing holding is never read as
                    // a zero (wire_rule_operands g02), so it is told only once a leg of this act opens it.
                    let opening = match (standing.holding_of(*unit, measure), self.began.contains(unit)) {
                        (InMeasure::Holds(balance), _started_here_or_not) => balance,
                        (InMeasure::NeverOpened, true) => 0,
                        (InMeasure::NeverOpened, false) => match landed.next() {
                            Some(first) => first,
                            None => continue,
                        },
                    };
                    // Where a holding ends is the net of the whole act (design.md section 5: "Each measure sums to zero per act; sides are
                    // checked after it"), not each running total: the sum is held in a type wider than an amount, so a leg order whose partial
                    // sums pass the range of an amount ends where the net says. Only an end past the range of an amount is refused.
                    let net = landed.try_fold(i128::from(opening), |sum, minor| sum.checked_add(i128::from(minor))).ok_or(record::refusal::Refusal::AmountOverflow).map_err(Cause::of_record)?;
                    let after = record::amount::of_net(net).map_err(Cause::of_record)?;
                    balances.push(Balance::of(*unit, measure, after));
                }
            }
            let earlier = if self.began.contains(unit) {
                Vec::new()
            } else {
                facts
                    .keys()
                    .filter_map(|attribute| match standing.agent_of(*unit, *attribute) {
                        AssertedBy::Agent(agent) => Some(Earlier::of(*unit, *attribute, agent)),
                        AssertedBy::NeverStated | AssertedBy::TakenBack | AssertedBy::TriggerHeldOut => None,
                    })
                    .collect()
            };
            // The attributes the act states of the unit, as its start, its changes or its paths stated them, kept with its facts.
            let _first = told.insert(*unit, Told { stated: asserted.clone(), earlier, balances });
        }
        self.acting.told = told;
        Ok(self)
    }
}
