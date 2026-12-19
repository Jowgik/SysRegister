//! Builds the lookup of a unit's holdings.

use crate::record::value::names::HoldingColumn;
use sea_query::{Iden, Index, IndexCreateStatement};

/// The table's own statements, each a step of the schema.
impl HoldingColumn {
    /// The step that makes the holdings of one unit and measure found by a key, as `fact::current_lookup` does for facts.
    #[must_use]
    pub fn current_lookup() -> IndexCreateStatement {
        Index::create()
            .name(Iden::to_string(&HoldingColumn::Current))
            .table(HoldingColumn::Table)
            .col(HoldingColumn::Wall)
            .col(HoldingColumn::Unit)
            .col(HoldingColumn::Measure)
            .to_owned()
    }
}
