//! Gives the operators what they read of a judged unit.

use crate::kind_rules::kinds::subject::Subject;
use crate::kind_rules::refusal::Rule;
use base::fact::{Fact, FactValue};
use base::id::Uuid;
use operators::rule::{Context, Member};
use std::collections::BTreeMap;
use unit::refusal::Refusal as KindRefusal;

impl Subject<'_> {
    /// The facts a unit states after the act, as the operators read them.
    pub(super) fn stated(facts: &BTreeMap<Uuid, FactValue>) -> Vec<Fact> {
        facts.iter().map(|(attribute, value)| Fact::of(*attribute, value.clone())).collect()
    }

    /// What a rule or a guard reads of one unit: its facts as they stand after the act, at the act's time.
    pub(super) fn context<'f>(unit: Uuid, stated: &'f [Fact], time: i64) -> Result<Context<'f>, Rule> {
        Context::of(unit, stated, Member::Absent, time).map_err(KindRefusal::from).map_err(Rule::Unit)
    }
}
