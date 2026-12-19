//! A change as fields of its version's leaf.

use super::change::Change;
use super::opens::Opens;
use base::leaf::Field;

impl<M> Change<M> {
    /// Every field of the change, in one fixed order, for the leaf.
    pub(super) fn fields(&self) -> Vec<Field<'_>> {
        match self {
            Self::Fact(fact) => vec![
                Field::Int(Opens::Fact.number()),
                Field::Id(fact.attribute()),
                Field::Int(fact.value().fact_type().number()),
                Field::Bytes(fact.value().encode().into()),
                fact.stance().field(),
                Field::Int(fact.line()),
            ],
            Self::Holding(holding) => vec![
                Field::Int(Opens::Holding.number()),
                Field::Id(holding.measure()),
                Field::Int(holding.amount()),
                Field::Int(holding.balance()),
                Field::Int(holding.line()),
            ],
        }
    }
}
