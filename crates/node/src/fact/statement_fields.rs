//! A statement as fields of its version's leaf.

use super::checked::Checked;
use super::statement::Statement;
use base::fact::Fact;
use base::leaf::Field;
use record::fact::Stance;

impl<F: Checked> Statement<F> {
    /// The statement as fields of its version's leaf.
    pub(crate) fn fields(&self) -> [Field<'static>; 4] {
        leaf_fields(&self.stored_fact(), self.stance.clone())
    }
}

impl Statement<Fact> {
    /// The stored statement as fields of its version's leaf.
    pub(crate) fn stored_fields(&self) -> [Field<'static>; 4] {
        leaf_fields(&self.fact, self.stance.clone())
    }
}

/// The one formula of a statement in a version's leaf: the fact's own fields (`base::fact::Fact::fields`) and whether it is
/// asserted. A version made and a version read back both pass through it.
fn leaf_fields(fact: &Fact, stance: Stance) -> [Field<'static>; 4] {
    let [attribute, fact_type, value] = fact.fields();
    [attribute, fact_type, value, stance.field()]
}
