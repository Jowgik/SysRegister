//! Says whether a balance, a fact or a rule makes one unit break a version of its kind.

use crate::kind_rules::act_plan::{Acting, InMeasure, Pinning, Standing, modding};
use crate::kind_rules::kinds::{Began, Held, HeldKind, HeldValue, Subject, WallKinds};
use crate::kind_rules::refusal::Rule;
use crate::kind_rules::suggest::Breaks;
use base::fact::FactValue;
use base::id::Uuid;
use operators::rule::Balance;
use std::collections::BTreeMap;

impl WallKinds {
    /// The cause, other than its state or a repeated unique value, for which the unit `unit` breaks the version `held`: a balance it
    /// holds in a measure the version drops or on a side the version refuses, a fact it states that the version does not describe, or
    /// a rule the version declares that it breaks. The balance is read against the kind it leaves (the measures a unit may hold value
    /// in are those the version left declares) through `Held::holds`; the facts and the rules through `Held::checks`, the door the
    /// writer judges an act by, with the act of a move told only what the unit holds (`Acting::standing`).
    ///
    /// # Errors
    /// `UnitWithoutKind` for a unit the standing holds under no kind property; the refusal of `modding` or of `resolved`; a refusal of a
    /// balance, a fact or a rule that is not the kind's own, carried whole (a unit whose read cannot be made is never counted as one
    /// that blocks).
    pub(super) fn held_breaks(&self, held: &Held, unit: Uuid, standing: &impl Standing, time: i64) -> Result<Option<Breaks>, Rule> {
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
        let facts: BTreeMap<Uuid, FactValue> = match standing.opened_facts_of(unit) {
            Ok(facts) => facts.into_iter().map(|fact| (fact.attribute(), fact.value().clone())).collect(),
            // A sealed value the standing cannot open stops the read, as an unreadable state does: it is never judged as the sealed bytes.
            Err(_unopened) => return Err(Rule::NodeStateUnreadable),
        };
        let acting = Acting::standing(unit, balances);
        match after.checks(&Subject::Unit { unit, facts: &facts, began: Began::Changed, acting: &acting }, time) {
            Ok(()) => Ok(None),
            Err(Rule::Unit(refusal)) => Ok(Some(Breaks::Refused(refusal))),
            Err(other) => Err(other),
        }
    }
}
