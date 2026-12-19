//! The facets grown by what a kind declares.

use crate::records::business_date::BusinessDate;
use crate::records::facets::Facets;
use crate::records::sensitivity::Sensitivity;
use crate::refusal::Refusal;
use crate::unique::Comparison;
use base::id::Uuid;
use operators::rule::Rule;
use std::collections::BTreeSet;
use std::collections::btree_map::Entry;

impl Facets {
    /// A step from the state `from`, one the kind names, to the state `to`, which the kind names from then on.
    pub(super) fn then(&mut self, from: &str, to: &str) -> Result<(), Refusal> {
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

    /// The fact of `attribute` unique among the kind's units, compared exactly: no two of them hold one value of it. The
    /// attribute must be one the kind describes; the declaration is the kind's, and the writer enforces it over the kind's units
    /// in the wall.
    pub(super) fn unique(&mut self, attribute: Uuid) -> Result<(), Refusal> {
        self.unique_by(attribute, Comparison::exact())
    }

    /// The fact of `attribute` unique among the kind's units, compared by `comparison`: exact, or ignoring case with the folding
    /// table it pins. The attribute must be one the kind describes.
    pub(super) fn unique_by(&mut self, attribute: Uuid, comparison: Comparison) -> Result<(), Refusal> {
        if !self.attributes.contains_key(&attribute) {
            return Err(Refusal::AttributeNotInKind);
        }
        let _before = self.unique.insert(attribute, comparison);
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
