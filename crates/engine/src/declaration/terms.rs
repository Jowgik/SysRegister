//! The declarations that stand in a wall.

use super::end;
use super::end::Endable;
use super::fact::{self, FactDeclarationRow, FactEndRow};
use super::measure::{MeasureEndRow, MeasureRow};
use super::refusal;
use base::id::Uuid;
use base::mark::Read;
use std::collections::BTreeMap;

/// The declarations of every kind that stand in a wall: what a fact may state and the measures a unit may hold value in.
/// Made only by `of`, from the declarations the engine read and the ends it read for them; what each kind allows is the
/// kind's own (`admit` and `declares` in fact.rs, `holds` in measure.rs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Terms {
    /// The fact declarations that stand, keyed by the attribute each declares: one stands for an attribute at a time.
    pub(super) facts: BTreeMap<Uuid, FactDeclarationRow<Read>>,
    /// The measure declarations that stand, keyed by the measure each declares.
    pub(super) measures: BTreeMap<Uuid, MeasureRow<Read>>,
}

impl Terms {
    /// The declarations of `wall` that stand among those the engine read: a declaration an end names does not stand.
    ///
    /// # Errors
    /// `AttributeAlreadyDeclared` or `MeasureAlreadyDeclared` when two that stand declare the same (`Endable::standing`).
    pub fn of(
        wall: Uuid,
        facts: Vec<FactDeclarationRow<Read>>,
        fact_ends: &BTreeMap<end::Ending, FactEndRow<Read>>,
        measures: Vec<MeasureRow<Read>>,
        measure_ends: &BTreeMap<end::Ending, MeasureEndRow<Read>>,
    ) -> Result<Self, refusal::Refusal> {
        Ok(Self { facts: FactDeclarationRow::<Read>::standing(wall, facts, fact_ends)?, measures: MeasureRow::<Read>::standing(wall, measures, measure_ends)? })
    }

    /// The fact declarations that stand here, in the order of their attributes.
    pub fn declarations(&self) -> impl Iterator<Item = &fact::FactDeclaration> {
        self.facts.values().map(FactDeclarationRow::<Read>::declaration)
    }

    /// The fact type of the declaration that stands for `attribute`: one keyed read of the declarations, by the attribute.
    ///
    /// # Errors
    /// `AttributeNotDeclared` when no declaration stands for it.
    pub fn fact_type_of(&self, attribute: Uuid) -> Result<base::fact::FactType, refusal::FactRefusal> {
        Ok(self.facts.get(&attribute).ok_or(refusal::FactRefusal::Declaration(refusal::Refusal::AttributeNotDeclared))?.declaration().limits().fact_type())
    }
}
