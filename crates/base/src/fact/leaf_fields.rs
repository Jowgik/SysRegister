//! A fact as fields of a leaf.

use super::held_fact::Fact;
use crate::leaf::Field;

impl Fact {
    /// The fact as fields of its holder's leaf, in a fixed order: its value is encoded for the leaf, so the fields own it.
    #[must_use]
    pub fn fields(&self) -> [Field<'static>; 3] {
        [Field::Id(self.attribute), Field::Int(self.fact_type().number()), Field::Bytes(self.encode().into())]
    }
}
