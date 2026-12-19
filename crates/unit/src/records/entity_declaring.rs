//! An entity grown by what it declares beside its facets.

use crate::records::entity::Entity;
use crate::records::valued::Valued;
use crate::refusal::Refusal;
use base::id::Uuid;
use record::value::Sides;
use std::collections::BTreeSet;

impl Entity {
    /// The entity with a link: the field `field` names the unit of the kind `target` a start of it joins through a node of the kind
    /// `through` that begins in its state `state`, which the start must name or not as `need` says (founder-rulings.md#place, 2026-12-01). A unit carries no relation
    /// fact; the node is the only record of the link.
    ///
    /// # Errors
    /// `LinkRepeated` when the field is declared already; the abstract unit's refusal of a name.
    pub fn linked(mut self, field: &str, target: &str, through: &str, need: base::fact::Need) -> Result<Self, Refusal> {
        self.facets.links = self.facets.links.with(field, target, through, need)?;
        Ok(self)
    }

    /// As `linked`, the node a start begins for the link stating the state `state` of its node kind (founder-rulings.md#place,
    /// 2026-12-01, "yes").
    ///
    /// # Errors
    /// As `linked`.
    pub fn linked_in(mut self, field: &str, target: &str, through: &str, state: &str, need: base::fact::Need) -> Result<Self, Refusal> {
        self.facets.links = self.facets.links.with_state(field, target, through, state, need)?;
        Ok(self)
    }

    /// The entity declares its measures, none yet, and the two sides it declares at its start (whether it may owe and whether it
    /// may hold). Declared once: the list is declared, never assumed.
    #[must_use]
    pub fn valued(mut self, sides: Sides) -> Self {
        self.value = Valued::Declared { measures: BTreeSet::new(), sides };
        self
    }

    /// The entity with `measure` among the measures it may hold value in.
    ///
    /// # Errors
    /// `ValueNotDeclared` when the entity has not declared its measures with `valued`, `MeasureRepeated` when it names it already.
    pub fn measuring(mut self, measure: Uuid) -> Result<Self, Refusal> {
        match &mut self.value {
            Valued::Declared { measures, .. } => {
                if measures.insert(measure) { Ok(self) } else { Err(Refusal::MeasureRepeated) }
            }
            Valued::Undeclared => Err(Refusal::ValueNotDeclared),
        }
    }
}
