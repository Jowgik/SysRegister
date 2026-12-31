//! Says whether a balance, a fact or a rule makes one unit break a version of its kind.

use crate::kind_rules::act_plan::{Acting, AssertedBy, DataStep, InMeasure, Pinning, Reached, Standing, modding};
use crate::kind_rules::kinds::{Began, Held, HeldKind, HeldValue, Subject, WallKinds};
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::suggest::Breaks;
use base::fact::{Fact, FactValue};
use base::id::Uuid;
use operators::rule::{Balance, Earlier};
use std::collections::BTreeMap;

impl WallKinds {
    /// The cause, other than its state or a repeated unique value, for which the unit `unit` breaks the version `held`: a balance it
    /// holds in a measure the version drops or on a side the version refuses, a fact it states that the version does not describe, or,
    /// for a unit the move's data step brings to the version, a rule the version declares that it breaks. The balance is read against
    /// the kind it leaves (the measures a unit may hold value in are those the version left declares) through `Held::holds`; the facts
    /// of a unit made before through `Held::describes`; the facts and the rules of a unit brought through `Held::checks`, the door the
    /// writer judges an act by, with the agent that signs the step.
    ///
    /// A rule of the version never judges a unit the step does not reach: it was made under a version before and stays valid under the
    /// rules it was made under, and each later act on it is judged under the version in force then (design.md 4.7: "A new version's rule
    /// does not judge the units made under the version before it").
    ///
    /// # Errors
    /// `UnitWithoutKind` for a unit the standing holds under no kind property; the refusal of `modding` or of `resolved`; a refusal of a
    /// balance, a fact or a rule that is not the kind's own, carried whole (a unit whose read cannot be made is never counted as one
    /// that blocks).
    pub(super) fn held_breaks(&self, held: &Held, unit: Uuid, step: &DataStep, standing: &impl Standing, time: i64) -> Result<Option<Breaks>, Rule> {
        let Pinning::Under(pin) = standing.pin_of(unit) else { return Err(Rule::UnitWithoutKind) };
        let after = modding(&pin, held)?;
        let before = self.resolved(&pin)?;
        let mut balances = Vec::new();
        for measure in before.measures() {
            if let InMeasure::Holds(minor) = standing.holding_of(unit, measure) {
                match after.holds(measure, minor) {
                    Ok(()) => balances.push(Balance::of(unit, measure, minor)),
                    Err(Rule::Unit(refusal)) => return Ok(Some(Breaks::Refused(refusal))),
                    Err(other) => return Err(other),
                }
            }
        }
        let judged = match step.reached(unit) {
            Reached::MadeBefore => {
                let stated: Vec<Uuid> = standing.facts_of(unit).iter().map(Fact::attribute).collect();
                after.describes(&stated)
            }
            Reached::Brought { agent, asserted } => {
                let facts: BTreeMap<Uuid, FactValue> = match standing.opened_facts_of(unit) {
                    Ok(facts) => facts.into_iter().map(|fact| (fact.attribute(), fact.value().clone())).collect(),
                    // A sealed value the standing cannot open stops the read, as an unreadable state does: it is never judged as the
                    // sealed bytes.
                    Err(_unopened) => return Err(Rule::NodeStateUnreadable),
                };
                let mut earlier = Vec::new();
                for attribute in facts.keys() {
                    match standing.agent_of(unit, *attribute) {
                        AssertedBy::Agent(before) => earlier.push(Earlier::of(unit, *attribute, before)),
                        AssertedBy::NeverStated | AssertedBy::TakenBack | AssertedBy::TriggerHeldOut => {}
                    }
                }
                let acting = Acting::stepping(agent, unit, asserted.clone(), earlier, balances);
                after.checks(&Subject::Unit { unit, facts: &facts, began: Began::Changed, acting: &acting }, time)
            }
        };
        match judged {
            Ok(()) => Ok(None),
            Err(Rule::Unit(refusal)) => Ok(Some(Breaks::Refused(refusal))),
            Err(other) => Err(other),
        }
    }
}
