//! Holds the facts of an act that names no kind to the generic kind of their atom.

use crate::kind_rules::kinds::stating::Stating;
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use unit::records::Describes;

impl Stating {
    /// The check the generic kind of the atom `self` owns over the facts stated under it, the door's case for an act that names no
    /// kind of its own: the generic kind `self` names describes no attribute, so a stated fact is refused `AttributeNotInKind`. Held
    /// here, beside `Held::checks`, so a kind's own `describes` is called from this file alone and the judge adds no check of its own.
    ///
    /// # Errors
    /// `Rule::Unit` with the generic kind's own `AttributeNotInKind`.
    pub fn checks(self, attributes: &[Uuid]) -> Result<(), Rule> {
        self.generic().describes(attributes.iter()).map_err(Rule::Unit)
    }
}
