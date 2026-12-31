//! A unit judged by the facets of its kind.

use crate::records::describes::Describes;
use crate::records::facets::Facets;
use crate::refusal::Refusal;
use base::fact::FactValue;
use base::id::Uuid;
use operators::rule::Context;
use std::collections::BTreeMap;

impl Facets {
    /// Every rule declared holds for what `context` reads.
    ///
    /// # Errors
    /// `Operator` of the first rule, in the order declared, that does not hold or cannot be read.
    pub fn judged(&self, context: &Context<'_>) -> Result<(), Refusal> {
        self.rules.judge(context)
    }

    /// A unit moves from the state `from` to the state `to`: a step the kind names.
    ///
    /// # Errors
    /// `TransitionRefused`.
    pub fn moves(&self, from: &str, to: &str) -> Result<(), Refusal> {
        if self.final_states.contains(from) || !self.steps_to(from, to) { Err(Refusal::TransitionRefused) } else { Ok(()) }
    }

    /// The facts a unit starts with are the kind's: each attribute is one the kind describes, and the state fact is the first
    /// state.
    ///
    /// # Errors
    /// `AttributeNotInKind`, `StateMissing` or `StartStateWrong`.
    pub fn begins(&self, facts: &BTreeMap<Uuid, FactValue>) -> Result<(), Refusal> {
        self.describes(facts.keys())?;
        let stated = facts.get(&self.state).ok_or(Refusal::StateMissing)?;
        if *stated == FactValue::text(&self.first)? { Ok(()) } else { Err(Refusal::StartStateWrong) }
    }

    /// The facts a unit stands with after a change are the kind's: each attribute is one the kind describes, and the state fact is
    /// still stated, since the kind requires a state of every unit from its start (founder-rulings.md, 2026-11-12: "state and facts
    /// are also required.") and a fact taken back leaves none.
    ///
    /// # Errors
    /// `AttributeNotInKind` or `StateMissing`.
    pub fn stays(&self, facts: &BTreeMap<Uuid, FactValue>) -> Result<(), Refusal> {
        self.describes(facts.keys())?;
        if facts.contains_key(&self.state) { Ok(()) } else { Err(Refusal::StateMissing) }
    }
}
