//! The facets grown by what a kind declares.

use crate::records::business_date::BusinessDate;
use crate::records::facets::Facets;
use crate::records::sensitivity::Sensitivity;
use crate::refusal::Refusal;
use crate::unique::UniqueKey;
use base::id::Uuid;
use operators::rule::Rule;
use std::collections::BTreeSet;
use std::collections::btree_map::Entry;

impl Facets {
    /// A step from the state `from`, one the kind names, to the state `to`, which the kind names from then on.
    pub(super) fn then(&mut self, from: &str, to: &str) -> Result<(), Refusal> {
        if self.final_states.contains(from) {
            return Err(Refusal::FinalStateReopened);
        }
        let reached = self.steps.get_mut(from).ok_or(Refusal::StateUnknown)?;
        let to = base::text::named(to)?;
        if !reached.insert(to.clone()) {
            return Err(Refusal::StepRepeated);
        }
        match self.steps.entry(to) {
            Entry::Vacant(new) => {
                let _leaves_none_yet = new.insert(BTreeSet::new());
            }
            Entry::Occupied(_named_already) => {}
        }
        Ok(())
    }

    /// A fact of `attribute`, marked `mark`, among the facts.
    pub(super) fn with(&mut self, attribute: Uuid, mark: Sensitivity) -> Result<(), Refusal> {
        match self.attributes.entry(attribute) {
            Entry::Vacant(new) => {
                let _marked = new.insert(mark);
                Ok(())
            }
            Entry::Occupied(_described) => Err(Refusal::AttributeRepeated),
        }
    }

    /// The ordered list of facts of `key` unique among the kind's units: no two of them hold one value of every fact in the key
    /// together. Every attribute of the key must be one the kind describes; a key over the same attributes in the same order
    /// replaces the earlier one in its place, so a comparison changed keeps the declared order.
    ///
    /// # Errors
    /// `AttributeNotInKind` when the kind does not describe one attribute of the key.
    pub(super) fn unique_key(&mut self, key: UniqueKey) -> Result<(), Refusal> {
        for attribute in key.attributes() {
            if !self.attributes.contains_key(&attribute) {
                return Err(Refusal::AttributeNotInKind);
            }
        }
        for held in &mut self.unique {
            if held.same_attributes(&key) {
                *held = key;
                return Ok(());
            }
        }
        self.unique.push(key);
        Ok(())
    }

    /// The fact of `attribute`, one the kind describes, marked fixed (write once): after a unit first asserts it, no later
    /// change or retract of that fact is allowed. The mark is the kind's, or a unit's mod's.
    ///
    /// # Errors
    /// `AttributeNotInKind` when the kind does not describe `attribute`.
    pub(super) fn fixed(&mut self, attribute: Uuid) -> Result<(), Refusal> {
        if !self.attributes.contains_key(&attribute) {
            return Err(Refusal::AttributeNotInKind);
        }
        let _new = self.fixed.insert(attribute);
        Ok(())
    }

    /// The state `state`, one the kind names, marked final (settled): it has no outgoing step, and no later version of the kind
    /// may add one.
    ///
    /// # Errors
    /// `StateUnknown` when the kind does not name the state; `FinalStateReopened` when the state already has an outgoing step.
    pub(super) fn settled(&mut self, state: &str) -> Result<(), Refusal> {
        if !self.names_state(state) {
            return Err(Refusal::StateUnknown);
        }
        if self.has_outgoing(state) {
            return Err(Refusal::FinalStateReopened);
        }
        let _new = self.final_states.insert(state.to_owned());
        Ok(())
    }

    /// The kind marks `attribute`, a fact it describes, as its business date: the as-of read finds its head by it. A kind marks
    /// one; a second is refused, as is an attribute the kind does not describe (founder-rulings.md, 2026-11-29, "C1").
    pub(super) fn mark_business_date(&mut self, attribute: Uuid) -> Result<(), Refusal> {
        if !self.attributes.contains_key(&attribute) {
            return Err(Refusal::AttributeNotInKind);
        }
        match self.business_date {
            BusinessDate::Marked(_marked) => Err(Refusal::BusinessDateRepeated),
            BusinessDate::Unmarked => {
                self.business_date = BusinessDate::Marked(attribute);
                Ok(())
            }
        }
    }

    /// `rule` among the rules over the facts.
    pub(super) fn ruled(&mut self, rule: Rule) -> Result<(), Refusal> {
        self.rules.declare(&self.attributes, rule)
    }
}
