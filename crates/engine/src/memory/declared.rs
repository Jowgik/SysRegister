//! Says which declarations of the wall stand.

use super::whole::Memory;
use crate::cause::Cause;
use crate::declaration::Terms;
use base::id::Uuid;

impl Memory {
    /// The declarations of `wall` that stand for `attributes` and `measures` (design.md section 6, step 5), from memory.
    ///
    /// # Errors
    /// The declaration's refusal of two standing declarations of one attribute or measure, as a cause.
    pub fn terms(&self, wall: Uuid, attributes: &[Uuid], measures: &[Uuid]) -> Result<Terms, Cause> {
        self.declared.terms(wall, attributes, measures, &self.built_in).map_err(|refusal| Cause::of_declaration(refusal.into()))
    }

    /// The fact type of the standing declaration of `attribute` in `wall`, for opening the sealed copy a stored command holds.
    ///
    /// # Errors
    /// `AttributeAlreadyDeclared` for two standing declarations of one attribute; `AttributeNotDeclared` when none stands;
    /// the declaration unit's refusal of a stored row.
    pub(crate) fn fact_type(&self, wall: Uuid, attribute: Uuid) -> Result<base::fact::FactType, crate::refusal::Refusal> {
        let terms = self
            .declared
            .terms(wall, &[attribute], &[], &self.built_in)
            .map_err(|refusal| crate::refusal::Refusal::from(crate::declaration::refusal::FactRefusal::from(refusal)))?;
        terms.fact_type_of(attribute).map_err(crate::refusal::Refusal::from)
    }

    /// The attributes whose declarations stand and require their fact at a start (JG314), from memory.
    ///
    /// # Errors
    /// As `terms`.
    pub fn required_facts(&self, wall: Uuid) -> Result<Vec<Uuid>, Cause> {
        self.declared.required_facts(wall).map_err(|refusal| Cause::of_declaration(refusal.into()))
    }
}
